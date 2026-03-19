use anyhow::{Error, Result};
use model2vec_rs::model::StaticModel;

pub struct Embedding(Vec<f32>);

pub struct Embedder {
    model: StaticModel,
}
impl Embedder {
    pub fn embed(&self, t: &str) -> Embedding {
        Embedding(self.model.encode_single(t))
    }
}

pub fn load_embedder() -> Result<Embedder, Error> {
    let model = StaticModel::from_pretrained(
        "minishlab/potion-base-2M", // Local path to model directory
        None, // Optional: bool to override model's default normalization. `None` uses model's config.
        None, // Optional: subfolder if model files are not at the root of the repo/path
        None,
    )?;
    let embedder = Embedder { model };
    Ok(embedder)
}

impl Embedding {
    pub fn as_bytes(self) -> Vec<u8> {
        self.0
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<u8>>()
    }
}
