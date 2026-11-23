use alloc::string::String;
use alloc::vec::Vec;
#[cfg(feature = "encoder")]
use alloc::vec;
#[cfg(feature = "encoder")]
use super::TimedStringsError;
#[cfg(feature = "encoder")]
use super::encoder::create_timed_strings_buffer;

/// A high-level representation of a timed string entry.
///
/// This enum allows constructing string templates that include literal text,
/// formatted timers, and combinations thereof.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TimedString {
    /// A formatted representation of an existing timer.
    ///
    /// The first field is the format byte, and the second is the timer ID.
    Timer(u8, u16),
    /// A literal UTF-8 string.
    Raw(String),
    /// A concatenation of other timed strings.
    Composed(Vec<TimedString>),
}

impl From<&str> for TimedString {
    fn from(s: &str) -> Self {
        TimedString::Raw(s.into())
    }
}


impl From<String> for TimedString {
    fn from(s: String) -> Self {
        TimedString::Raw(s)
    }
}

impl From<(u8, u16)> for TimedString {
    fn from((format, id): (u8, u16)) -> Self {
        TimedString::Timer(format, id)
    }
}

/// A handle to a string added to a [`TimedStringCollector`].
///
/// This handle can be converted to a final `u16` string ID after the collector
/// has been used to generate a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimedStringHandle(usize);

/// A collector for building a `TimedStrings` buffer.
///
/// It allows adding strings (raw, timer, or composed) and eventually
/// serializing them into a binary buffer.
#[cfg(feature = "encoder")]
pub struct TimedStringCollector {
    pool: Vec<InternalEntry>,
    handles: Vec<usize>,
    timer_id_width: usize,
}

#[cfg(feature = "encoder")]
#[derive(Clone, Debug, PartialEq, Eq)]
enum InternalEntry {
    Timer(u8, u16),
    Raw(Vec<u8>),
    Composed(Vec<usize>),
}

#[cfg(feature = "encoder")]
impl TimedStringCollector {
    /// Creates a new, empty collector.
    pub fn new(timer_id_width: usize) -> Self {
        Self {
            pool: Vec::new(),
            handles: Vec::new(),
            timer_id_width,
        }
    }

    /// Adds a timed string to the collector and returns a handle.
    pub fn add(&mut self, ts: TimedString) -> TimedStringHandle {
        let index = self.intern(ts);
        let handle = TimedStringHandle(self.handles.len());
        self.handles.push(index);
        handle
    }

    fn intern(&mut self, ts: TimedString) -> usize {
        match ts {
            TimedString::Timer(f, id) => {
                let entry = InternalEntry::Timer(f, id);
                if let Some(pos) = self.pool.iter().position(|e| e == &entry) {
                    pos
                } else {
                    self.pool.push(entry);
                    self.pool.len() - 1
                }
            }
            TimedString::Raw(s) => {
                let bytes = s.into_bytes();
                if let Some(pos) = self.pool.iter().position(|e| match e {
                    InternalEntry::Raw(b) => b == &bytes,
                    _ => false,
                }) {
                    pos
                } else {
                    self.pool.push(InternalEntry::Raw(bytes));
                    self.pool.len() - 1
                }
            }
            TimedString::Composed(parts) => {
                let part_indices: Vec<usize> = parts.into_iter().map(|p| self.intern(p)).collect();
                if let Some(pos) = self.pool.iter().position(|e| match e {
                    InternalEntry::Composed(p) => p == &part_indices,
                    _ => false,
                }) {
                    pos
                } else {
                    self.pool.push(InternalEntry::Composed(part_indices));
                    self.pool.len() - 1
                }
            }
        }
    }

    pub fn build(mut self, buffer: &mut [u8]) -> Result<(usize, TimedStringIds), TimedStringsError> {
        self.optimize();

        // 1. Separate entries by type and assign final IDs
        let mut timers = Vec::new();
        let mut raws = Vec::new();
        let mut composed = Vec::new();

        // Mapping from pool index to final ID
        let mut pool_to_id = vec![None; self.pool.len()];

        // Pass 1: Timers
        for (i, entry) in self.pool.iter().enumerate() {
            if let InternalEntry::Timer(f, tid) = entry {
                pool_to_id[i] = Some(timers.len() as u16);
                timers.push((*f, *tid));
            }
        }

        // Pass 2: Raws
        let timer_count = timers.len();
        for (i, entry) in self.pool.iter().enumerate() {
            if let InternalEntry::Raw(bytes) = entry {
                pool_to_id[i] = Some((timer_count + raws.len()) as u16);
                raws.push(bytes.clone());
            }
        }

        // Pass 3: Composed (must be topologically sorted)
        let raw_count = raws.len();
        let mut visited = vec![false; self.pool.len()];
        let mut temp_visited = vec![false; self.pool.len()];

        fn visit_composed(
            idx: usize,
            pool: &Vec<InternalEntry>,
            visited: &mut Vec<bool>,
            temp_visited: &mut Vec<bool>,
            pool_to_id: &mut Vec<Option<u16>>,
            composed: &mut Vec<Vec<u16>>,
            timer_count: usize,
            raw_count: usize,
        ) -> Result<(), TimedStringsError> {
            if temp_visited[idx] {
                return Err(TimedStringsError::InvalidReference); // Cycle detected
            }
            if visited[idx] {
                return Ok(());
            }

            if let InternalEntry::Composed(parts) = &pool[idx] {
                temp_visited[idx] = true;
                let mut refs = Vec::with_capacity(parts.len());
                for &part_idx in parts {
                    visit_composed(part_idx, pool, visited, temp_visited, pool_to_id, composed, timer_count, raw_count)?;
                    refs.push(pool_to_id[part_idx].ok_or(TimedStringsError::InvalidReference)?);
                }
                pool_to_id[idx] = Some((timer_count + raw_count + composed.len()) as u16);
                composed.push(refs);
                temp_visited[idx] = false;
            }
            visited[idx] = true;
            Ok(())
        }

        for i in 0..self.pool.len() {
            if let InternalEntry::Composed(_) = &self.pool[i] {
                visit_composed(i, &self.pool, &mut visited, &mut temp_visited, &mut pool_to_id, &mut composed, timer_count, raw_count)?;
            }
        }

        // 2. Map handles to final IDs
        let mut mapping = Vec::with_capacity(self.handles.len());
        for &h in &self.handles {
            mapping.push(pool_to_id[h].ok_or(TimedStringsError::InvalidReference)?);
        }

        // 3. Serialize
        let raw_strs: Vec<String> = raws.into_iter().map(|b| String::from_utf8(b).unwrap_or_default()).collect();
        let raw_refs: Vec<&str> = raw_strs.iter().map(|s| s.as_str()).collect();
        let composed_refs: Vec<&[u16]> = composed.iter().map(|v| v.as_slice()).collect();

        let size = create_timed_strings_buffer(
            &timers,
            &raw_refs,
            &composed_refs,
            self.timer_id_width,
            buffer
        )?;

        Ok((size, TimedStringIds { mapping }))
    }

    fn optimize(&mut self) {
        self.garbage_collect();
        self.optimize_raw_substrings();
        self.garbage_collect();
        self.optimize_composed_subsequences();
        self.garbage_collect();
    }

    fn garbage_collect(&mut self) {
        let mut new_pool = Vec::new();
        let mut old_to_new = vec![None; self.pool.len()];

        fn collect(
            idx: usize,
            pool: &Vec<InternalEntry>,
            new_pool: &mut Vec<InternalEntry>,
            old_to_new: &mut Vec<Option<usize>>,
        ) -> usize {
            if let Some(new_idx) = old_to_new[idx] {
                return new_idx;
            }

            let entry = match &pool[idx] {
                InternalEntry::Timer(f, id) => InternalEntry::Timer(*f, *id),
                InternalEntry::Raw(b) => InternalEntry::Raw(b.clone()),
                InternalEntry::Composed(parts) => {
                    let mut new_parts = Vec::with_capacity(parts.len());
                    for &p in parts {
                        new_parts.push(collect(p, pool, new_pool, old_to_new));
                    }
                    InternalEntry::Composed(new_parts)
                }
            };

            if let Some(pos) = new_pool.iter().position(|e| e == &entry) {
                old_to_new[idx] = Some(pos);
                pos
            } else {
                let pos = new_pool.len();
                new_pool.push(entry);
                old_to_new[idx] = Some(pos);
                pos
            }
        }

        let mut new_handles = Vec::new();
        for &h in &self.handles {
            new_handles.push(collect(h, &self.pool, &mut new_pool, &mut old_to_new));
        }

        self.pool = new_pool;
        self.handles = new_handles;
    }

    fn optimize_raw_substrings(&mut self) {
        loop {
            let mut best_saving = 0isize;
            let mut best_substring = Vec::new();

            let ss = if self.pool.len() > 256 { 2 } else { 1 };
            let os = 1; // Heuristic: assume 1 byte offset for simplicity in optimization decision

            // Find all raw strings currently in pool
            let raw_indices: Vec<usize> = self.pool.iter().enumerate()
                .filter_map(|(i, e)| if let InternalEntry::Raw(_) = e { Some(i) } else { None })
                .collect();

            // Check every pair of raws for common substrings
            for i in 0..raw_indices.len() {
                for j in i..raw_indices.len() {
                    let a = match &self.pool[raw_indices[i]] { InternalEntry::Raw(b) => b, _ => unreachable!() };
                    let _b = match &self.pool[raw_indices[j]] { InternalEntry::Raw(b) => b, _ => unreachable!() };

                    // Find all common substrings? No, let's just try all substrings of 'a' that are in 'b'
                    for start in 0..a.len() {
                        for end in (start + 1)..=a.len() {
                            let sub = &a[start..end];
                            if sub.len() < 3 { continue; } // Too short to be worth it anyway

                            // Count occurrences in all raws
                            let mut count = 0;
                            for &idx in &raw_indices {
                                let other = match &self.pool[idx] { InternalEntry::Raw(b) => b, _ => unreachable!() };
                                if other.windows(sub.len()).any(|w| w == sub) {
                                    count += 1;
                                }
                            }

                            if count < 2 { continue; }

                            // Saving formula: (count - 1) * len(sub) - (count + 1) * os - 2 * count * ss
                            // Wait, if 'sub' is already a Raw entry, we save more.
                            let already_exists = self.pool.iter().any(|e| match e {
                                InternalEntry::Raw(b) => b == sub,
                                _ => false
                            });

                            let saving = if already_exists {
                                (count as isize - 1) * sub.len() as isize - (count as isize) * (os + 2 * ss) as isize
                            } else {
                                (count as isize - 1) * sub.len() as isize - (count as isize + 1) * os as isize - (2 * count as isize) * ss as isize
                            };

                            if saving > best_saving {
                                best_saving = saving;
                                best_substring = sub.to_vec();
                            }
                        }
                    }
                }
            }

            if best_saving > 0 {
                self.extract_substring(&best_substring);
            } else {
                break;
            }
        }
    }

    fn extract_substring(&mut self, sub: &[u8]) {
        let sub_idx = if let Some(pos) = self.pool.iter().position(|e| match e {
            InternalEntry::Raw(b) => b == sub,
            _ => false
        }) {
            pos
        } else {
            self.pool.push(InternalEntry::Raw(sub.to_vec()));
            self.pool.len() - 1
        };

        for i in 0..self.pool.len() {
            if i == sub_idx { continue; }
            if let InternalEntry::Raw(b) = &self.pool[i] {
                if b.windows(sub.len()).any(|w| w == sub) {
                    let mut parts = Vec::new();
                    let mut last_pos = 0;
                    let b_clone = b.clone();
                    
                    let mut pos = 0;
                    while pos <= b_clone.len().saturating_sub(sub.len()) {
                        if &b_clone[pos..pos + sub.len()] == sub {
                            if pos > last_pos {
                                parts.push(self.intern_raw(b_clone[last_pos..pos].to_vec()));
                            }
                            parts.push(sub_idx);
                            pos += sub.len();
                            last_pos = pos;
                        } else {
                            pos += 1;
                        }
                    }
                    if last_pos < b_clone.len() {
                        parts.push(self.intern_raw(b_clone[last_pos..].to_vec()));
                    }
                    
                    self.pool[i] = InternalEntry::Composed(parts);
                }
            }
        }
    }

    fn intern_raw(&mut self, bytes: Vec<u8>) -> usize {
        if let Some(pos) = self.pool.iter().position(|e| match e {
            InternalEntry::Raw(b) => b == &bytes,
            _ => false
        }) {
            pos
        } else {
            self.pool.push(InternalEntry::Raw(bytes));
            self.pool.len() - 1
        }
    }

    fn optimize_composed_subsequences(&mut self) {
        loop {
            let mut best_saving = 0isize;
            let mut best_subsequence = Vec::new();

            let ss = if self.pool.len() > 256 { 2 } else { 1 };
            let os = 1;

            let composed_indices: Vec<usize> = self.pool.iter().enumerate()
                .filter_map(|(i, e)| if let InternalEntry::Composed(p) = e { 
                    if p.len() >= 2 { Some(i) } else { None }
                } else { None })
                .collect();

            for i in 0..composed_indices.len() {
                let a = match &self.pool[composed_indices[i]] { InternalEntry::Composed(p) => p, _ => unreachable!() };
                for start in 0..a.len() {
                    for end in (start + 2)..=a.len() {
                        let sub = &a[start..end];
                        
                        let mut count = 0;
                        for &idx in &composed_indices {
                            let other = match &self.pool[idx] { InternalEntry::Composed(p) => p, _ => unreachable!() };
                            if other.windows(sub.len()).any(|w| w == sub) {
                                count += 1;
                            }
                        }
                        
                        if count < 2 { continue; }
                        
                        let already_exists = self.pool.iter().any(|e| match e {
                            InternalEntry::Composed(p) => p == sub,
                            _ => false
                        });

                        let saving = if already_exists {
                            count as isize * (sub.len() as isize - 1) * ss as isize - (count as isize * ss as isize)
                        } else {
                            count as isize * (sub.len() as isize - 1) * ss as isize - (os as isize + sub.len() as isize * ss as isize)
                        };

                        if saving > best_saving {
                            best_saving = saving;
                            best_subsequence = sub.to_vec();
                        }
                    }
                }
            }

            if best_saving > 0 {
                self.extract_composed_subsequence(&best_subsequence);
            } else {
                break;
            }
        }
    }

    fn extract_composed_subsequence(&mut self, sub: &[usize]) {
        let sub_idx = self.intern_composed(sub.to_vec());

        for i in 0..self.pool.len() {
            if i == sub_idx { continue; }
            if let InternalEntry::Composed(p) = &self.pool[i] {
                if p.windows(sub.len()).any(|w| w == sub) {
                    let mut new_parts = Vec::new();
                    let mut last_pos = 0;
                    let p_clone = p.clone();
                    
                    let mut pos = 0;
                    while pos <= p_clone.len().saturating_sub(sub.len()) {
                        if &p_clone[pos..pos + sub.len()] == sub {
                            if pos > last_pos {
                                new_parts.extend_from_slice(&p_clone[last_pos..pos]);
                            }
                            new_parts.push(sub_idx);
                            pos += sub.len();
                            last_pos = pos;
                        } else {
                            pos += 1;
                        }
                    }
                    if last_pos < p_clone.len() {
                        new_parts.extend_from_slice(&p_clone[last_pos..]);
                    }
                    self.pool[i] = InternalEntry::Composed(new_parts);
                }
            }
        }
    }

    fn intern_composed(&mut self, parts: Vec<usize>) -> usize {
        if let Some(pos) = self.pool.iter().position(|e| match e {
            InternalEntry::Composed(p) => p == &parts,
            _ => false
        }) {
            pos
        } else {
            self.pool.push(InternalEntry::Composed(parts));
            self.pool.len() - 1
        }
    }
}

/// A mapper from [`TimedStringHandle`] to the final `u16` string ID.
#[cfg(feature = "encoder")]
pub struct TimedStringIds {
    mapping: Vec<u16>,
}

#[cfg(feature = "encoder")]
impl TimedStringIds {
    /// Returns the final ID for the given handle.
    pub fn get(&self, handle: TimedStringHandle) -> u16 {
        self.mapping[handle.0]
    }
}

/// Creates a [`TimedString::Composed`] from multiple parts.
///
/// This macro provides a convenient way to combine multiple [`TimedString`] parts,
/// such as literal strings and timers, into a single composed string.
///
/// # Examples
///
/// ```
/// # extern crate alloc;
/// # use timer_encoding::timed_format;
/// # use timer_encoding::timed_strings::TimedString;
/// let timer = TimedString::Timer(0xB7, 42);
/// let msg = timed_format!(timer, " until new year.");
/// ```
#[macro_export]
macro_rules! timed_format {
    ($($part:expr),* $(,)?) => {
        $crate::timed_strings::TimedString::Composed(alloc::vec![
            $($crate::timed_strings::TimedString::from($part)),*
        ])
    };
}
