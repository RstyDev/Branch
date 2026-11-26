use ego_tree::NodeRef;
use scraper::{ElementRef, Html, Node, Selector};
// use eframe::egui;
use std::{collections::HashMap, fs, path::PathBuf, sync::Arc};



// pub fn load_image(ctx: &egui::Context, path: &str) -> egui::TextureHandle {
//     let image = image::open(path).expect("Failed to load image").to_rgba8();

//     let size = [image.width() as usize, image.height() as usize];

//     let pixels = image.into_raw();

//     let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);

//     ctx.load_texture(path, color_image, egui::TextureOptions::LINEAR)
// }
pub fn load_logo_path() -> Option<String> {
    let assets_dir = PathBuf::from("./assets/logo");

    fs::read_dir("./assets/logo")
        .expect("Failed to read assets directory")
        .filter_map(|res| res.ok().map(|dir| dir.path()))
        .find(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "webp"
                        )
                    })
        })
        .map(|path| path.to_string_lossy().replace('\\', "/"))
}

pub fn load_image_paths() -> Vec<(String, Arc<[u8]>)> {
    let assets_dir = PathBuf::from("./assets");

    fs::read_dir(assets_dir)
        .expect("Failed to read assets directory")
        .filter_map(|res| res.ok().map(|dir| dir.path()))
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "webp"
                        )
                    })
        })
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .map(|p|{
            let b = std::fs::read(&p).expect("couldn't read").into();
            (p,b)
        })
        .collect()
}


pub fn extract_verses(html: &str) -> Vec<String> {
    let document = Html::parse_document(html);
    // println!("html: {:#?}",document.tree);

    let verse_selector = Selector::parse(".ver").unwrap();

    document
        .select(&verse_selector)
        .map(|verse| {
            verse
                .text()
                .collect::<Vec<_>>()
                .join("")
                .trim()
                .to_string()
        })
        .collect()
}

pub fn extract_chapters(html: &str, map: &mut Vec<(String,Vec<Chapter>)>) {
    let document = Html::parse_document(html);

    let chapter_selector =
        Selector::parse("div.chapter").unwrap();

    let title_selector =
        Selector::parse("p.cn").unwrap();
    
    for chapter in document.select(&chapter_selector) {
        let id = chapter
                .value()
                .attr("id")
                .unwrap_or_default()
                .to_string();

            let title = chapter
                .select(&title_selector)
                .next()
                .map(element_text)
                .unwrap_or_default();
            // println!("Chapter: {}",title);
            
            let number = match title.split(" ").last().map(|s|s.parse::<u8>().ok()).flatten(){
                Some(n) => n,
                None => 0,
            };
            let title = title.rsplit_once(' ').map(|(before,_)|before).unwrap_or(&title).trim().to_string();

            let verses = extract_verses_from_chapter(chapter);

            let chapter = Chapter {
                id,
                number,
                verses,
            };
            if !title.is_empty(){
                if let Some((_, chapters)) = map
                    .iter_mut()
                    .find(|(book_title, _)| book_title == &title)
                {
                    chapters.push(chapter);
                } else {
                    map.push((title, vec![chapter]));
                }
            }
    }
    // document
    //     .select(&chapter_selector)
    //     .map(|chapter| {
    //         let id = chapter
    //             .value()
    //             .attr("id")
    //             .unwrap_or_default()
    //             .to_string();

    //         let title = chapter
    //             .select(&title_selector)
    //             .next()
    //             .map(element_text)
    //             .unwrap_or_default();
    //         // println!("Chapter: {}",title);
    //         let number = match title.split(" ").last().map(|s|s.parse::<u8>().ok()).flatten(){
    //             Some(n) => n,
    //             None => 0,
    //         };

    //         let verses = extract_verses_from_chapter(chapter);

    //         Chapter {
    //             id,
    //             number,
    //             verses,
    //         }
    //     })
    //     .collect();
}

fn extract_verses_from_chapter(
    chapter: ElementRef<'_>,
) -> Vec<Verse> {
    let mut verses = Vec::new();
    let mut current_verse: Option<Verse> = None;

    for node in chapter.descendants() {
        // Detectamos el comienzo de un nuevo versículo.
        if let Some(element) = ElementRef::wrap(node) {
            if is_verse_marker(element) {
                if let Some(mut verse) = current_verse.take() {
                    verse.text = normalize_whitespace(&verse.text);

                    if !verse.text.is_empty() {
                        verses.push(verse);
                    }
                }

                let id = element
                    .value()
                    .attr("id")
                    .unwrap_or_default()
                    .to_string();

                let number = element
                    .text()
                    .collect::<String>()
                    .trim()
                    .parse::<u32>()
                    .unwrap_or_default();

                current_verse = Some(Verse {
                    id,
                    number: number as u16,
                    text: String::new(),
                });

                continue;
            }
        }

        let Node::Text(text_node) = node.value() else {
            continue;
        };

        // Todavía no encontramos el primer marcador de versículo.
        let Some(verse) = current_verse.as_mut() else {
            continue;
        };

        // No incluir el número ubicado dentro de span.ver/span.ver2.
        if has_verse_marker_ancestor(node) {
            continue;
        }

        // No incluir letras de referencias ni números de notas.
        if has_ignored_ancestor(node) {
            continue;
        }

        append_text(&mut verse.text, text_node);
    }

    // Guardar el último versículo.
    if let Some(mut verse) = current_verse {
        verse.text = normalize_whitespace(&verse.text);

        if !verse.text.is_empty() {
            verses.push(verse);
        }
    }

    verses
}

fn is_verse_marker(element: ElementRef<'_>) -> bool {
    if element.value().name() != "span" {
        return false;
    }

    element
        .value()
        .classes()
        .any(|class| class == "ver" || class == "ver2")
}

fn has_verse_marker_ancestor(node: NodeRef<'_, Node>) -> bool {
    node.ancestors().any(|ancestor| {
        ElementRef::wrap(ancestor)
            .is_some_and(is_verse_marker)
    })
}

fn has_ignored_ancestor(node: NodeRef<'_, Node>) -> bool {
    node.ancestors().any(|ancestor| {
        let Some(element) = ElementRef::wrap(ancestor) else {
            return false;
        };

        let tag = element.value().name();

        if matches!(
            tag,
            "script" | "style" | "title" | "head"
        ) {
            return true;
        }

        element.value().classes().any(|class| {
            matches!(
                class,
                "enref" | "fnref" | "xref" | "comma"
            )
        })
    })
}

fn element_text(element: ElementRef<'_>) -> String {
    normalize_whitespace(
        &element
            .text()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn append_text(destination: &mut String, text: &str) {
    let text = text.trim();

    if text.is_empty() {
        return;
    }

    if !destination.is_empty()
        && needs_space(destination, text)
    {
        destination.push(' ');
    }

    destination.push_str(text);
}

fn needs_space(previous: &str, next: &str) -> bool {
    let Some(first) = next.chars().next() else {
        return false;
    };

    // No agregar espacio antes de puntuación.
    !matches!(
        first,
        '.' | ',' | ';' | ':' | '?' | '!' | '»' | ')' | ']'
    ) && !previous.ends_with('«')
        && !previous.ends_with('¿')
        && !previous.ends_with('¡')
        && !previous.ends_with('(')
}

fn normalize_whitespace(text: &str) -> String {
    text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
#[derive(Debug, Clone)]
pub struct Verse {
    id: String,
    number: u16,
    text: String,
}

impl Verse {
    pub fn new(id: String, number: u16, text: String) -> Self {
        Self { id, number, text }
    }
    pub fn number(&self) -> u16 {
        self.number
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}



#[derive(Debug, Clone)]
pub struct Chapter {
    id: String,
    number: u8,
    verses: Vec<Verse>
}

impl Chapter {
    pub fn new(id: String, number: u8, verses: Vec<Verse>) -> Self {
        Self { id, number, verses }
    }
    pub fn number(&self) -> u8 {
        self.number
    }
    pub fn verses(&self) -> &Vec<Verse> {
        &self.verses
    }
}