use reqwest::Client;
use serde::Deserialize;
use std::rc::Rc;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Image {
    pub id: usize,
    pub name: String,
    pub url: Option<String>,
}

#[derive(Clone)]
pub struct Images {
    url: String,
    full_list: Vec<usize>,
    pub images: Rc<Vec<Image>>,
    pub current_index: usize,
}

impl Images {
    pub fn new(url: &str) -> Self {
        Self {
            url: url.to_string(),
            full_list: Vec::new(),
            images: Rc::new(Vec::new()),
            current_index: 0,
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

    pub fn get_next_images(&mut self, range: usize) {
        fn to_custom_protocol_url(url: &str, image_id: usize) -> String {
            let base_url = url.replace("http://", "myprotocol://");

            format!("{base_url}/{image_id}")
        }

        let end_index = (self.current_index + range).min(self.full_list.len());
        let images_id = &self.full_list[self.current_index..end_index];

        let mut current_images = (*self.images).clone();

        for &image_id in images_id {
            let image = Image {
                id: image_id,
                name: format!("Imagen: {image_id}"),
                url: Some(to_custom_protocol_url(&self.url, image_id)),
            };
            current_images.push(image);
        }

        self.images = Rc::new(current_images);
        self.current_index = end_index;
    }

    pub fn has_more_images(&self) -> bool {
        self.current_index < self.full_list.len()
    }
}
