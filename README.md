# OutSpec
A media check tool built with Rust. It uses FFprobe under the hood. OutSpec looks at audio and video streams. It applies rules you write in TOML files for delivery. When something breaks, it tells you where. The reports are machine-readable. I made it for validation you can run again and again. It works well in CI.
