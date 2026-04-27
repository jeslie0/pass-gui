// This module contains functions required to use pass. We need to
// query pass to get a list of known passwords, then also use pass to
// get the chosen password.

use std::{path::PathBuf, process::Stdio};

fn update_files(vec: &mut Vec<PathBuf>, base: &PathBuf) {
    let dir = std::fs::read_dir(base).unwrap();
    for entry in dir {
        let path = entry.unwrap().path();
        if path.is_file() {
            match path.extension() {
                Some(ext) => {
                    // Only extract accounts for encrypted files.
                    if ext.to_str().unwrap() == "gpg" {
                        vec.push(path);
                    }
                }
                None => continue,
            }
        } else if path.is_dir() {
            // Skip .git!
            if path.file_name().unwrap() == ".git" {
                continue;
            }
            update_files(vec, &path);
        }
    }
}

fn get_password_file_paths(base: &PathBuf) -> Vec<PathBuf> {
    let mut files = Vec::new();
    update_files(&mut files, base);

    files.sort_by(|a, b| {
        if a.to_str().unwrap() < b.to_str().unwrap() {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });

    files
}

pub fn get_accounts(base: &PathBuf) -> Vec<String> {
    let mut accounts: Vec<String> = Vec::new();
    let files = get_password_file_paths(&base);

    for file in files {
        let account = file.strip_prefix(&base).unwrap().with_extension("");
        accounts.push(account.to_string_lossy().into_owned());
    }

    return accounts;
}

pub fn copy_password(account: &str) {
    std::process::Command::new("pass")
        .args(["show", "--clip", account])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
}
