## Getting Started

### Feature Flags
- `encoder`: Enables the high-level builder and encoding functionality.
- `std`: Enables `std` support (primarily for error types). Default is `no_std`.

### Encoding a Simple Message
The `TimerMessageBuilder` provides a high-level API to create complete timer messages using logical components and handles.

```rust
use timer_encoding::encoder::*;

let mut builder = TimerMessageBuilder::new();

// 1. Define resources
// Textures and strings are automatically deduplicated by the builder.
let color_red = builder.add_texture(Texture::Color(ColorValue::new_static(255, 0, 0)));
let text_hello = builder.add_string("Hello!");

// 2. Construct a Canvas
// Elements are layered in the order they are added.
let canvas = Canvas::new()
    .add_textured_shape(
        TextShape::new(
            text_hello,
            PositionValue::new_static(0, 0),
            HorizontalAnchor::Left,
            VerticalAnchor::Top,
            0, // Font ID
            12 // Font height
        ),
        color_red
    );

// 3. Define Segments
// Segments define the timeline and which canvas to show.
let segment = builder.add_raw_segment(5000, canvas); // 5 seconds
builder.set_starting_segment(segment);

// 4. Build and Encode
let message = builder.build().expect("Failed to build message");
let mut buffer = [0u8; 1024];
let size = message.encode(&mut buffer).expect("Failed to encode message");
```

### Encoding with Timers
The builder handles all internal ID assignments and reference resolution for timers.

```rust
use timer_encoding::encoder::*;

let mut builder = TimerMessageBuilder::new();

// Define a timer configuration: 10 minute duration, starting now (offset 0)
let timer = builder.add_timer_configuration(TimerConfigParams {
    offset: 0,
    duration: 600_000,
});

// Define a timer string using the timer and a format (e.g., MM:SS)
let format = hour_minute(false, true); // Leading zero for minutes, no overflow
let timer_text = builder.add_timer_string(timer, format);

// Now use `timer_text` in a `TextShape` as shown above.
```

### Decoding a Message
Decoding is available by default and does not require the `encoder` feature.

```rust
use timer_encoding::TimerMessage;

let data: &[u8] = &encoded_bytes;
let (message, _size) = TimerMessage::decode(data).expect("Decoding failed");

// Access components lazily
println!("Timers: {}", message.timer_configurations.total_count().unwrap());
println!("Strings: {}", message.timed_strings.count());
println!("Textures: {}", message.textures.textures.len());

// Resolve which segment/canvas should be displayed at a specific absolute time
let now_ms = 1732206000000; // Some absolute timestamp in ms
if let Ok(segment_id) = message.get_timer_segment_id_at_timestamp(now_ms) {
    let segment = message.timer_segments.get_timer_segment(segment_id).unwrap();
    // Use the segment (e.g., to get the Canvas)
}
```

## Module Overview

| Module | Function | Dependencies / Connections |
| :--- | :--- | :--- |
| `value` | Provides core data types for animations and styling, such as colors, positions, angles, and interpolation logic. | Base module with no internal dependencies. |
| `time_format` | Handles the rendering of timestamps and dates into strings based on a compact 1-byte format specification. | Base module; used by `timed_strings` to format timer values. |
| `timer_configuration` | Defines the structure for individual timer configurations (offset and duration) in 6, 8, or 10-byte formats. | Base module; represents a single timer's properties. |
| `timer_configurations` | Manages a collection of timer configurations, allowing efficient lookup by a global index. | Depends on `timer_configuration`. Connected via timer indices. |
| `timed_strings` | Manages a pool of static and dynamic strings. Dynamic strings can embed timers that update in real-time. | Depends on `time_format` (for rendering) and `timer_configurations` (via **Timer ID**). |
| `textures` | Defines graphical elements like shapes, icons, and canvases. Can use textures (colors, gradients, or other canvases). | Depends on `value` (for properties) and `timed_strings` (for rendering text within shapes). |
| `timer_segments` | Defines a timeline of segments (raw or composed). Controls which canvas is displayed and how time flows. | Depends on `textures` (for display) and `timer_configurations` (via **Timer ID** to resolve segment durations). |
