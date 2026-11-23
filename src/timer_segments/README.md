# Timer Segments

The `timer_segments` module provides functionality for defining and resolving complex timer sequences. It allows for hierarchical segment definitions, enabling reusability and compact representation of repeating timer patterns.

## Overview

A timer sequence is composed of multiple segments, each identified by a unique ID. There are two primary types of segments:

1.  **Raw Segment**: The basic building block. It has a fixed duration in milliseconds and an associated `Canvas` (a collection of visual elements to display).
2.  **Composed Segment**: A container that repeats a sequence of other segment IDs (either raw or composed) a specified number of times.

## TimerSegments Structure

The `TimerSegments` struct is the main entry point for interacting with encoded timer data. It manages:
-   A collection of all segments.
-   A `starting_id` that defines where the sequence begins.
-   A `restart` flag indicating whether the sequence should loop indefinitely.

## Finding the Active Segment by Timestamp

To determine which raw segment should be active at a specific time (in milliseconds) since the timer started, you can use the `get_timer_segment_id_by_time_since_start` method.

### Resolution Logic

1.  **Total Duration Calculation**: The system first calculates the total duration of the sequence starting from the `starting_id`, recursively accounting for all composed segments and their repetitions.
2.  **Looping/Termination**:
    -   If `restart` is **true**: The input timestamp is taken modulo the total duration (`timestamp % total_duration`), effectively looping the sequence.
    -   If `restart` is **false**: If the timestamp exceeds the total duration, the ID of the very last raw segment in the sequence is returned.
3.  **Recursive Resolution**: The active segment ID is resolved by traversing the hierarchy:
    -   If the current ID refers to a **Raw Segment**, that ID is returned.
    -   If it refers to a **Composed Segment**, the system:
        1. Calculates the duration of one full iteration of its internal sequence.
        2. Determines the relative time within that sequence using modulo.
        3. Iterates through the sequence, accumulating durations until it finds the sub-segment containing the target time.
        4. Recursively calls the resolution logic on that sub-segment.

### Example Usage

```rust
// Assuming `ts` is an instance of `TimerSegments`
let timestamp_ms = 5500;
match ts.get_timer_segment_id_by_time_since_start(timestamp_ms) {
    Ok(segment_id) => {
        let view = ts.get_timer_segment(segment_id).unwrap();
        if let TimerSegmentView::Raw { duration_ms, canvas } = view {
            println!("At {}ms, active segment is {} with duration {}ms", 
                     timestamp_ms, segment_id, duration_ms);
        }
    }
    Err(e) => eprintln!("Error resolving segment: {:?}", e),
}
```

## Internal Methods

- `get_duration(id)`: Returns the total duration of a segment (recursive).
- `get_timer_segment(id)`: Returns a `TimerSegmentView` for inspection.
- `resolve_id_at_time(id, time_ms, depth)`: Internal recursive helper for time-based resolution.
