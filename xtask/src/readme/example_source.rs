// Copyright 2025 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the Apache License, Version 2.0
// http://www.apache.org/licenses/LICENSE-2.0
// SPDX-License-Identifier: Apache-2.0

// An example file a README section is synced from: its code is everything
// after the copyright header and the blank line that ends it.
pub struct ExampleSource {
    text: String,
}

impl ExampleSource {
    pub fn new(text: &str) -> Self {
        Self {
            text: String::from(text),
        }
    }

    // The code as a list of lines, rejoined with one trailing newline.
    pub fn code(&self) -> String {
        let lines: Vec<&str> = self.text.lines().collect();
        lines[self.header_lines().min(lines.len())..].join("\n") + "\n"
    }

    // The code as the text split on its newlines, so a trailing newline leaves
    // an empty last line, rejoined with one more newline.
    pub fn split_code(&self) -> String {
        let lines: Vec<&str> = self
            .text
            .split('\n')
            .map(|line| line.trim_end_matches('\r'))
            .collect();
        lines[self.header_lines().min(lines.len())..].join("\n") + "\n"
    }

    pub fn use_lines(&self) -> Vec<String> {
        self.text
            .lines()
            .filter(|line| line.starts_with("use "))
            .map(String::from)
            .collect()
    }

    fn header_lines(&self) -> usize {
        let comments = self
            .text
            .lines()
            .take_while(|line| line.starts_with("//"))
            .count();
        comments + 1
    }
}
