use reqwest::blocking::get;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // Print a header to indicate the crawler is starting
    println!("🌐 Parallel Web Crawler");

    // List of URLs to fetch (including one invalid URL to demonstrate error handling)
    let urls = vec![
        "https://www.rust-lang.org",
        "https://www.google.com",
        "https://docs.rs",
        "https://httpbin.org/delay/1",
        "https://thisurldoesnotexist.com", // intentionally fails
    ];

    // Number of worker threads in the pool
    let pool_size = 4;

    // Create a channel for sending URLs to workers; specify String type explicitly
    let (tx, rx): (mpsc::Sender<String>, mpsc::Receiver<String>) = mpsc::channel();
    // Wrap the receiver in Arc<Mutex<...>> so it can be shared safely among threads
    let rx = Arc::new(Mutex::new(rx));

    // Spawn 'pool_size' worker threads
    for i in 0..pool_size {
        let rx = Arc::clone(&rx); // Clone the Arc pointer for this worker
        thread::spawn(move || loop {
            // Lock the mutex and block until a URL is received or the channel is closed
            let url = match rx.lock().unwrap().recv() {
                Ok(u) => u,      // Got a URL to fetch
                Err(_) => break, // Channel closed, exit the loop
            };
            println!("🧵 Worker {} fetching: {}", i, url);

            // Perform the HTTP GET request and print the result or error
            match fetch_url(&url) {
                Ok(status) => println!("✅ {} => {}", url, status),
                Err(e) => println!("❌ {} => {}", url, e),
            }
        });
    }

    // Send each URL down the channel for workers to process
    for url in urls {
        tx.send(url.to_string()).unwrap();
    }

    // Sleep long enough to let all threads finish fetching
    thread::sleep(Duration::from_secs(5));
}

/// Blocking fetch of a URL, returning its HTTP status as a String
fn fetch_url(url: &str) -> Result<String, reqwest::Error> {
    // Perform the GET request; the '?' operator returns early on error
    let response = get(url)?;
    // Format the status code into a readable string
    Ok(format!("Status: {}", response.status()))
}
