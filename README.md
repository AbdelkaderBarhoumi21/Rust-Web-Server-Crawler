# 🕷️ Rust Parallel Web Crawler

A high-performance, multi-threaded web crawler built with Rust that demonstrates efficient concurrency patterns.

## Features

- 🚀 **Multi-threaded architecture** with configurable thread pool
- 🔗 **Channel-based communication** using `std::sync::mpsc`
- 🔒 **Thread-safe operations** with `Arc<Mutex<T>>`
- 🌍 **HTTP requests** via `reqwest::blocking`
- ✔️ **Comprehensive error handling**
- 📊 **Worker-specific logging**
