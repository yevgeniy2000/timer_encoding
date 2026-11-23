use alloc::vec::Vec;
use crate::textures::Canvas;
#[cfg(feature = "encoder")]
use super::TimerSegmentsError;

#[derive(Debug, Clone, PartialEq)]
pub enum TimerSegment {
    Raw {
        duration_ms: u64,
        canvas: Canvas,
    },
    Composed {
        repetition_count: u8,
        sequence: Vec<TimerSegmentHandle>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimerSegmentHandle(pub(crate) usize);

pub struct TimerSegmentIds {
    pub ids: Vec<u32>,
}

#[cfg(feature = "encoder")]
#[derive(Debug, Clone, PartialEq)]
enum InternalSegment {
    Raw {
        duration_ms: u64,
        canvas: Canvas,
    },
    Composed {
        repetition_count: u8,
        sequence: Vec<usize>,
    },
}

#[cfg(feature = "encoder")]
pub struct TimerSequenceCollector {
    pool: Vec<InternalSegment>,
    handles: Vec<usize>,
    id_len: usize,
    text_id_size: usize,
    restart: bool,
}

#[cfg(feature = "encoder")]
impl TimerSequenceCollector {
    pub fn new(id_len: usize, text_id_size: usize, restart: bool) -> Self {
        Self {
            pool: Vec::new(),
            handles: Vec::new(),
            id_len,
            text_id_size,
            restart,
        }
    }

    pub fn add(&mut self, segment: TimerSegment) -> TimerSegmentHandle {
        let index = self.intern(segment);
        let handle = TimerSegmentHandle(self.handles.len());
        self.handles.push(index);
        handle
    }

    fn intern(&mut self, segment: TimerSegment) -> usize {
        match segment {
            TimerSegment::Raw { duration_ms, canvas } => {
                let internal = InternalSegment::Raw { duration_ms, canvas };
                if let Some(pos) = self.pool.iter().position(|s| s == &internal) {
                    pos
                } else {
                    self.pool.push(internal);
                    self.pool.len() - 1
                }
            }
            TimerSegment::Composed { repetition_count, sequence } => {
                let seq_indices: Vec<usize> = sequence.iter().map(|h| self.handles[h.0]).collect();
                let internal = InternalSegment::Composed { repetition_count, sequence: seq_indices };
                if let Some(pos) = self.pool.iter().position(|s| s == &internal) {
                    pos
                } else {
                    self.pool.push(internal);
                    self.pool.len() - 1
                }
            }
        }
    }

    pub fn build(self, starting_handle: TimerSegmentHandle, buffer: &mut [u8]) -> Result<(usize, TimerSegmentIds), TimerSegmentsError> {
        use super::encoder::create_timer_segments_buffer;

        if starting_handle.0 >= self.handles.len() {
            return Err(TimerSegmentsError::PositionOutOfBounds);
        }

        let mut raws = Vec::new();
        let mut composed = Vec::new();
        
        // Maps internal pool index to (type, index_in_type)
        // type: 0 = raw, 1 = composed
        let mut pool_map = Vec::with_capacity(self.pool.len());
        
        for segment in &self.pool {
            match segment {
                InternalSegment::Raw { duration_ms, canvas } => {
                    pool_map.push((0, raws.len()));
                    raws.push((*duration_ms, canvas.clone()));
                }
                InternalSegment::Composed { repetition_count: _, sequence: _ } => {
                    pool_map.push((1, composed.len()));
                    composed.push(segment.clone());
                }
            }
        }
        
        let r = raws.len();
        let starting_id = {
            let internal_idx = self.handles[starting_handle.0];
            let (t, idx) = pool_map[internal_idx];
            if t == 0 {
                idx as u32
            } else {
                (r + idx) as u32
            }
        };

        let mut final_composed = Vec::with_capacity(composed.len());
        for c in composed {
            if let InternalSegment::Composed { repetition_count, sequence } = c {
                let mut new_seq = Vec::with_capacity(sequence.len());
                for &old_idx in &sequence {
                    let (t, idx) = pool_map[old_idx];
                    let new_id = if t == 0 { idx as u32 } else { (r + idx) as u32 };
                    new_seq.push(new_id);
                }
                final_composed.push((repetition_count, new_seq));
            }
        }

        let size = create_timer_segments_buffer(
            self.id_len,
            self.text_id_size,
            self.restart,
            starting_id,
            &raws,
            &final_composed,
            buffer
        )?;

        let mut ids = Vec::with_capacity(self.handles.len());
        for &h in &self.handles {
            let (t, idx) = pool_map[h];
            let new_id = if t == 0 { idx as u32 } else { (r + idx) as u32 };
            ids.push(new_id);
        }

        Ok((size, TimerSegmentIds { ids }))
    }
}
