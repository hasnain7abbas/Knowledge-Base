use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chunk {
    pub id: String,
    pub text: String,
    pub document_id: String,
    pub filename: String,
    pub chunk_index: usize,
    pub start_char: usize,
    pub end_char: usize,
}

pub struct ChunkConfig {
    pub chunk_size: usize,
    pub chunk_overlap: usize,
}

impl Default for ChunkConfig {
    fn default() -> Self {
        Self {
            chunk_size: 2000,
            chunk_overlap: 200,
        }
    }
}

impl ChunkConfig {
    pub fn for_code() -> Self {
        Self {
            chunk_size: 3000,
            chunk_overlap: 300,
        }
    }
}

/// Recursive character text splitter.
/// Splits on paragraph > newline > sentence > word boundaries.
pub fn chunk_text(
    text: &str,
    document_id: &str,
    filename: &str,
    config: &ChunkConfig,
) -> Vec<Chunk> {
    let separators = ["\n\n", "\n", ". ", " "];
    let raw_chunks = recursive_split(text, &separators, config.chunk_size);

    let mut chunks = Vec::new();
    let mut search_start = 0;

    for (i, raw) in raw_chunks.iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(pos) = text[search_start..].find(trimmed) {
            let actual_start = search_start + pos;
            let actual_end = actual_start + trimmed.len();

            chunks.push(Chunk {
                id: format!("{}-{}", document_id, i),
                text: trimmed.to_string(),
                document_id: document_id.to_string(),
                filename: filename.to_string(),
                chunk_index: i,
                start_char: actual_start,
                end_char: actual_end,
            });

            // Advance search start with overlap
            search_start = if actual_end > config.chunk_overlap {
                actual_end - config.chunk_overlap
            } else {
                actual_end
            };
        }
    }

    chunks
}

fn recursive_split(text: &str, separators: &[&str], chunk_size: usize) -> Vec<String> {
    if text.len() <= chunk_size {
        return vec![text.to_string()];
    }

    for (i, sep) in separators.iter().enumerate() {
        let parts: Vec<&str> = text.split(sep).collect();
        if parts.len() > 1 {
            let mut result = Vec::new();
            let mut current = String::new();

            for part in parts {
                if current.len() + part.len() + sep.len() > chunk_size && !current.is_empty() {
                    result.push(current.clone());
                    current.clear();
                }
                if !current.is_empty() {
                    current.push_str(sep);
                }
                current.push_str(part);
            }
            if !current.is_empty() {
                result.push(current);
            }

            // Recursively split any still-too-large chunks
            let remaining_seps = &separators[i + 1..];
            if !remaining_seps.is_empty() {
                result = result
                    .into_iter()
                    .flat_map(|chunk| {
                        if chunk.len() > chunk_size {
                            recursive_split(&chunk, remaining_seps, chunk_size)
                        } else {
                            vec![chunk]
                        }
                    })
                    .collect();
            }

            return result;
        }
    }

    // Fallback: hard split at chunk_size on char boundaries
    let mut result = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let end = (start + chunk_size).min(text.len());
        // Find nearest char boundary
        let end = if end < text.len() {
            text[..end]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(end)
        } else {
            end
        };
        result.push(text[start..end].to_string());
        start = end;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_short_text() {
        let chunks = chunk_text("Hello world", "doc1", "test.txt", &ChunkConfig::default());
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, "Hello world");
    }

    #[test]
    fn test_chunk_splits_on_paragraphs() {
        let text = "First paragraph.\n\nSecond paragraph.\n\nThird paragraph.";
        let config = ChunkConfig {
            chunk_size: 30,
            chunk_overlap: 5,
        };
        let chunks = chunk_text(text, "doc1", "test.txt", &config);
        assert!(chunks.len() > 1);
    }
}
