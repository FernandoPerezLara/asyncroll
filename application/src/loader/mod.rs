use reqwest::Client;
use serde::Deserialize;
use std::rc::Rc;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Image {
    pub id: usize,
    pub name: String,
    pub url: Option<String>,
}

pub struct Images {
    url: String,
    full_list: Vec<usize>,
    pub images: Rc<Vec<Image>>,
}

impl Images {
    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            full_list: Vec::new(),
            images: Rc::new(Vec::new()),
        }
    }

    pub async fn fetch(&mut self) -> Result<(), String> {
        match Client::new().get(self.url.clone()).send().await {
            Ok(response) => match response.json::<Vec<Image>>().await {
                Ok(json) => {
                    self.full_list = json.into_iter().map(|img| img.id).collect();

                    Ok(())
                },
                Err(error) => Err(format!("Failed to parse JSON: {error}")),
            },
            Err(error) => Err(format!("Failed to fetch images: {error}")),
        }
    }

    pub fn get_image(&mut self, index: usize, range: usize) {
        let end_index = (index + range).min(self.full_list.len());
        let images_id = &self.full_list[index..end_index];

        let mut new_images = Vec::new();
        for &image_id in images_id {
            let image = Image {
                id: image_id,
                name: format!("Imagen: {image_id}"),
                url: Some(format!("{}/{}", self.url, image_id)),
            };
            new_images.push(image);
        }

        self.images = Rc::new(new_images);
    }
}
