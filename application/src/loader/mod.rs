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
    pub full_list: Vec<usize>,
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

    pub async fn fetch(&mut self) -> Result<bool, String> {
        match Client::new().get(&self.url).send().await {
            Ok(response) => match response.json::<Vec<Image>>().await {
                Ok(json) => {
                    let initial_count = self.full_list.len();

                    for image in json {
                        if !self.full_list.contains(&image.id) {
                            self.full_list.push(image.id);
                        }
                    }

                    Ok(self.full_list.len() - initial_count > 0)
                },
                Err(error) => Err(format!("Failed to parse JSON: {error}")),
            },
            Err(error) => Err(format!("Failed to fetch images: {error}")),
        }
    }

    pub fn get_next_images(&mut self, range: usize) {
        let end_index = (self.current_index + range).min(self.full_list.len());
        let mut current_images = (*self.images).clone();

        for &image_id in &self.full_list[self.current_index..end_index] {
            let url = self.url.replace("http://", "myprotocol://");
            current_images.push(Image {
                id: image_id,
                name: format!("Imagen: {image_id}"),
                url: Some(format!("{url}/{image_id}")),
            });
        }

        self.images = Rc::new(current_images);
        self.current_index = end_index;
    }

    pub fn has_more_images(&self) -> bool {
        self.current_index < self.full_list.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_images_new_initialization() {
        let images = Images::new("http://localhost:3000/image");

        assert_eq!(images.url, "http://localhost:3000/image");
        assert_eq!(images.full_list.len(), 0);
        assert_eq!(images.images.len(), 0);
        assert_eq!(images.current_index, 0);
        assert!(!images.has_more_images());
    }

    #[test]
    fn test_get_next_images_functionality() {
        let mut images = Images::new("http://localhost:3000/image");
        images.full_list = vec![10, 20, 30, 40, 50];

        images.get_next_images(3);

        assert_eq!(images.images.len(), 3);
        assert_eq!(images.current_index, 3);
        assert!(images.has_more_images());

        let first_image = &images.images[0];
        assert_eq!(first_image.id, 10);
        assert_eq!(first_image.name, "Imagen: 10");
        assert_eq!(first_image.url, Some("myprotocol://localhost:3000/image/10".to_string()));

        images.get_next_images(10);
        assert_eq!(images.images.len(), 5);
        assert_eq!(images.current_index, 5);
        assert!(!images.has_more_images());
    }
}
