pub mod agents;
pub mod api;
pub mod attention;
pub mod autodiff;
pub mod config;
pub mod india;
pub mod intelligence;
pub mod live_data;
pub mod memory;
pub mod multimodal;
pub mod neural;
pub mod optim;
pub mod security;
pub mod tensor;
pub mod tokenizer;
pub mod tools;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod integration_tests {
    use crate::{
        attention,
        india::{Language, scheduled_languages},
        memory::{MemoryEntry, MemoryStore, SourceMetadata},
        multimodal::{classify_path, InputKind},
        tokenizer::ByteTokenizer,
    };

    #[test]
    fn tokenizer_round_trip() {
        let t = ByteTokenizer;
        let s = "DESTRO ಕನ್ನಡ AI";
        assert_eq!(t.decode(&t.encode(s)), s);
    }

    #[test]
    fn memory_retrieves_relevant_entry() {
        let mut m = MemoryStore::default();
        m.add(MemoryEntry::new(
            "causal attention",
            "Causal attention prevents access to future positions.",
            SourceMetadata::local("unit-test"),
        ));
        assert_eq!(m.search("causal attention", 2).len(), 1);
    }

    #[test]
    fn image_type_is_classified_not_claimed_analyzed() {
        assert_eq!(classify_path("photo.webp"), InputKind::Image);
    }

    #[test]
    fn language_registry_contains_kannada() {
        assert!(scheduled_languages().contains(&Language::Kannada));
    }

    #[test]
    fn attention_output_shape() {
        let q = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        let out = attention::causal_attention(&q, &q, &q).unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].len(), 2);
    }
}
