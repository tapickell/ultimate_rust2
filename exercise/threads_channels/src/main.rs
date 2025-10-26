// Silence some warnings so they don't distract from the exercise.
#![allow(dead_code, unused_imports, unused_variables)]
use crossbeam::channel;
use std::thread;
use std::time::Duration;

fn sleep_ms(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

fn expensive_sum(v: Vec<i32>) -> i32 {
    // Pretend our fancy little filter-map-sum is expensive and takes 500ms
    sleep_ms(500);
    println!("Child thread: just about finished");
    v.iter().filter(|&x| x % 2 == 0).map(|x| x * x).sum()
}

fn main() {
    let my_vector = vec![2, 5, 1, 0, 4, 3];
    let handle = thread::spawn(|| expensive_sum(my_vector));

    for letter in vec!["a", "b", "c", "d", "e", "f"] {
        println!("Main thread: Processing the letter '{}'", letter);
        sleep_ms(200);
    }

    let result = handle.join();
    let sum = result.unwrap();
    println!("The child thread's expensive sum is {}", sum);

        let (tx, rx) = channel::bounded(10);
        let tx2 = tx.clone();

        // Thread A
        let handle_a = thread::spawn(move || {
            sleep_ms(0);
            tx2.send("Thread A: 1").unwrap();
            sleep_ms(200);
            tx2.send("Thread A: 2").unwrap();
        });

        sleep_ms(100); // Make sure Thread A has time to get going before we spawn Thread B

        // Thread B
        let handle_b = thread::spawn(move || {
            sleep_ms(0);
            tx.send("Thread B: 1").unwrap();
            sleep_ms(200);
            tx.send("Thread B: 2").unwrap();
        });

        for msg in rx {
            println!("Main thread: Received {}", msg);
        }

        let _ = handle_b.join().unwrap();
        let _ = handle_a.join().unwrap();

    // Challenge: Make two child threads and give them each a receiving end to a channel.  From the
    // main thread loop through several values and print each out and then send it to the channel.
    // On the child threads print out the values you receive. Close the sending side in the main
    // thread by calling `drop(tx)` (assuming you named your sender channel variable `tx`).  Join
    // the child threads.
    println!("Main thread: Exiting.")
}
