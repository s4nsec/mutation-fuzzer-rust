use std::fs;
use std::fs::File;
use std::io::prelude::*;
use rand::{thread_rng, Rng};
use std::process::Command;
use regex::Regex;
use std::collections::HashMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// .
fn _fully_mutate_content(buffer: &mut Vec<u8>) {

    let mut rng = thread_rng();
    //println!("[+] Original content: {:?}", buffer);

    for i in 0..buffer.len() {
        let random_number = rng.gen_range(0..=255);
        buffer[i] = random_number;
    }

    //println!("[+] Modified content: {:?}", buffer);

    
}

fn one_byte_mutate_content(buffer: &mut Vec<u8>) {
    let mut rng = thread_rng();
    let random_number = rng.gen_range(0..buffer.len());
    let random_number2 = rng.gen_range(0..=255);
    buffer[random_number] = random_number2;
    
}

fn _one_byte_zero_mutate_content(buffer: &mut Vec<u8>){
    let mut rng = thread_rng();
    let random_number = rng.gen_range(0..buffer.len());
    let zero = 0;
    buffer[random_number] = zero;
}

fn _one_byte_255_mutate_content(buffer: &mut Vec<u8>) {
    let mut rng = thread_rng();
    let random_number = rng.gen_range(0..buffer.len());
    let tff = 255;
    buffer[random_number] = tff;
}

fn _range_zero_byte_mutate_content(buffer: &mut Vec<u8>) {
    let mut rng = thread_rng();
    let interval = rng.gen_range(0..buffer.len()/2);
    //println!("[+] Number of bytes to mutate: {}", interval);
    let zero_byte = 0;
    let mut start = rng.gen_range(0..buffer.len());
    //println!("[+] Start index: {}", start);
    let end = {
        if start + interval > buffer.len() {
            start = 0;
            start + interval
        }
        else{
            start+interval
        }
    };
    //println!("[+] End index: {}", end);
    println!("[+] Start index: {}", start);
    println!("[+] End index: {}", end);
    for i in start..end {
        buffer[i] = zero_byte;
    }
}

fn _range_255_byte_mutate_content(buffer: &mut Vec<u8>) {
    let mut rng = thread_rng();
    let interval = rng.gen_range(0..buffer.len()/2);
    //println!("[+] Number of bytes to mutate: {}", interval);
    let tff_byte = 255;
    let mut start = rng.gen_range(0..buffer.len());
    //println!("[+] Start index: {}", start);
    let end = {
        if start + interval > buffer.len() {
            start = 0;
            start + interval
        }
        else{
            start+interval
        }
    };
    //println!("[+] End index: {}", end);
    for i in start..end {
        buffer[i] = tff_byte;
    }
}

// fn null_byte_mutate_content(buffer: &mut Vec<u8>, size: u64) {
//     let mut buffer = buffer.into_iter().map(|byte| Some(byte)).collect::<Vec<u8>>();
//     let buffer_bytes: Vec<u8> = buffer.clone().into_iter()
//         .flatten()
//         .collect();
//     let mut rng = thread_rng();
//     let random_number = rng.gen_range(0..=size) as usize;
//     //let null_val = None;
//     //let index: Option<u8> = Some(random_number as u8);
//     println!("[+] Element to be changed: {}", random_number);
//     println!("[+] Element at that index: {:?}", buffer.get(random_number));
//     if let Some(element) = buffer.get_mut(random_number){
//         *element = None;
//     }
// }

/// Save a buffer to the corpus directory
fn save_to_corpus(buffer: &[u8], corpus_type: &str, bug_id: Option<&str>) -> std::io::Result<String> {
    let corpus_dir = match corpus_type {
        "crash" => "corpus/crashes",
        "interesting" => "corpus/interesting",
        "seed" => "corpus/seeds",
        _ => "corpus/interesting",
    };

    // Ensure the directory exists
    fs::create_dir_all(corpus_dir)?;

    // Generate a unique filename using timestamp and bug ID if available
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();

    let filename = if let Some(bug) = bug_id {
        format!("{}/crash_bug_{}_{}_{:x}.bin", corpus_dir, bug, timestamp,
                md5_hash(buffer))
    } else {
        format!("{}/input_{}_{:x}.bin", corpus_dir, timestamp, md5_hash(buffer))
    };

    fs::write(&filename, buffer)?;
    Ok(filename)
}

/// Simple hash function to help identify unique inputs
fn md5_hash(data: &[u8]) -> u64 {
    let mut hash: u64 = 0;
    for (i, &byte) in data.iter().enumerate() {
        hash = hash.wrapping_add((byte as u64).wrapping_mul((i as u64).wrapping_add(1)));
    }
    hash
}

/// Load all corpus files from a directory
fn load_corpus_files(corpus_dir: &str) -> std::io::Result<Vec<Vec<u8>>> {
    let mut corpus_entries = Vec::new();

    let path = Path::new(corpus_dir);
    if !path.exists() {
        return Ok(corpus_entries);
    }

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_file() {
            match fs::read(&path) {
                Ok(data) => {
                    println!("[+] Loaded corpus file: {:?} ({} bytes)", path, data.len());
                    corpus_entries.push(data);
                }
                Err(e) => {
                    println!("[-] Failed to read corpus file {:?}: {}", path, e);
                }
            }
        }
    }

    println!("[+] Loaded {} corpus entries from {}", corpus_entries.len(), corpus_dir);
    Ok(corpus_entries)
}

fn main() -> std::io::Result<()> {

    println!("Enter the file path: ");
    //let mut user_input = String::new();
    //io::stdin().read_line(&mut user_input).expect("Failed to read user input");
    let user_input = String::from("/home/m4st3rm1nd/Downloads/cross.jpg");
    println!("[+] Your file path is: {}", user_input);
    let mut file = File::open(user_input.trim()).expect("Failed to open file");

    let metadata = std::fs::metadata(user_input.trim()).expect("Failed to get file metadata");
    let size: u64 = metadata.len();
    println!("[+] File size: {}", size);

    let mut buffer = vec![0; size as usize];
    file.read_exact(&mut buffer).expect("Failed to read file");
    //let mut buffer = buffer.into_iter().map(|byte| Some(byte)).collect::<Vec<Option<u8>>>();
    //println!("[+] File content: {:?}", buffer);
    //println!("[+] File content as string: {:?}", String::from_utf8_lossy(&buffer));

    // Save the initial seed file to the corpus
    println!("[+] Saving initial seed to corpus...");
    match save_to_corpus(&buffer, "seed", None) {
        Ok(filename) => println!("[+] Saved seed file: {}", filename),
        Err(e) => println!("[-] Failed to save seed file: {}", e),
    }

    // Load existing corpus files
    println!("[+] Loading corpus files...");
    let mut corpus = load_corpus_files("corpus/seeds")?;
    let crashes = load_corpus_files("corpus/crashes")?;

    // Add crash files to corpus for mutation
    corpus.extend(crashes);

    // for element in buffer.iter_mut(){
    //     *element = 0;
    // }
    //println!("[+] After 0 out File content: {:?}", buffer);
    //let new_file = String::from("/home/m4st3rm1nd/Documents/test2.jpg");
    
    //println!("[+] Writing modified file to a new file: {}", new_file);
    //fs::write(new_file, &buffer).expect("Failed to write file");

    let another_file = String::from("/home/m4st3rm1nd/Documents/test3.jpg");
    let mut cmd_another_file = another_file.clone();
    let mut test_another_file = String::from("/home/m4st3rm1nd/Documents/test3.jpg");
    let mut clone_test_another_file = test_another_file.clone();
    let mut stderr_vector: Vec<String> = Vec::new();
    //let mut stderr_element = String::new();
    let mut bug_counts: HashMap<String, u32> = HashMap::new();
    for _i in 0..20000{
        //println!("[+] vector content at the beginning: {:?}", stderr_vector);
        //fully_mutate_content(&mut buffer);
        //one_byte_mutate_content(&mut buffer);
        
        one_byte_mutate_content(&mut buffer);
        
        fs::write(&mut clone_test_another_file, &buffer).expect("Failed to write file");

        let output = Command::new("/home/m4st3rm1nd/Downloads/jpeg2bmp")
            //.arg("/home/m4st3rm1nd/Downloads/jpeg2bmp")
            .arg(&mut cmd_another_file)
            .arg("test3.bmp")
            .output()
            .expect("failed to execute process");

        
        //println!("status: {}", output.status);
        //println!("stdout: {}",String::from_utf8_lossy(&output.stdout));

        let cmd_std_err = String::from_utf8_lossy(&output.stderr);
        //println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        stderr_vector.push(cmd_std_err.to_string());
        //println!("cmd_std_err.to_string(): {}", cmd_std_err.to_string());
        //println!("[+] vector content at the middle: {:?}", stderr_vector);

        if cmd_std_err.to_string().contains("Triggering Bug"){
            let re = Regex::new(r"#(\d+)").unwrap();
            let mut bug_number = String::new();
            if let Some(captures) = re.captures(&cmd_std_err.to_string()) {
                bug_number = captures[1].to_string();
                let bug_number_clone = bug_number.clone();
                match bug_number_clone.as_str(){
                    bug => {
                        let bug_clone = bug.to_string();
                        let count = bug_counts.entry(bug_clone).or_insert_with(|| 0);
                        *count += 1;
                    }
                }
            }

            // Save the crash-triggering input to the corpus
            match save_to_corpus(&buffer, "crash", Some(&bug_number)) {
                Ok(filename) => println!("[+] Saved crash to corpus: {}", filename),
                Err(e) => println!("[-] Failed to save crash: {}", e),
            }

            let filename_start = "/home/m4st3rm1nd/Documents/test-";
            let filename_middle = filename_start.to_string() + &bug_number;
            let filename_full = filename_middle.to_string() + ".jpg";
            //println!("[+] Filename full: {}", filename_full);
            fs::rename(&mut test_another_file, filename_full).expect("Failed to write the file");
        //     if !stderr_vector.contains(&cmd_std_err.to_string()) {
        //         //println!("[+] Triggering Bug");
        //         println!("[+] Triggering Bug");
        //         println!("[+] Bug: {}", String::from_utf8_lossy(&output.stderr));
        //         //println!("stderr: {}", String::from_utf8_lossy(&output.stderr));
        //     }
        //     else{
        //         println!("[+++] Triggering Bug");
        //     }
            
        }
        
    }
    //println!("Bug Counts: {:?}", bug_counts);
    for (bug, count) in bug_counts{
        println!("[+] Bug: {}, Count: {}", bug, count);
    }
    stderr_vector.sort();
    stderr_vector.dedup();
    println!("[+] Final vector content: {:?}", stderr_vector);
    
    drop(file);
    drop(clone_test_another_file);
    
    Ok(())
}
