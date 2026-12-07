use ego_tree::NodeRef;
use scraper::{ElementRef, Html, Node, Selector};
use serde::Serialize;
use std::{fs::File, path::Path};
// use eframe::egui;
use std::{fs, path::PathBuf, sync::Arc};
pub type VerseIndex = [usize; 3];
pub type VerseRange = Vec<VerseIndex>;

// pub fn load_image(ctx: &egui::Context, path: &str) -> egui::TextureHandle {
//     let image = image::open(path).expect("Failed to load image").to_rgba8();

//     let size = [image.width() as usize, image.height() as usize];

//     let pixels = image.into_raw();

//     let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);

//     ctx.load_texture(path, color_image, egui::TextureOptions::LINEAR)
// }

pub fn write_json<T: Serialize>(
    path: impl AsRef<Path>,
    data: &T,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, data)?;

    Ok(())
}

pub fn parse_reference(book_index: usize, input: &str) -> Option<VerseRange> {
    let mut result = Vec::new();

    // Ejemplos:
    // "1:1-3"
    // "1:1-3,5,7-9"
    // "1:2-3;2:1"
    for chapter_group in input.split(';') {
        let chapter_group = chapter_group.trim();

        let (chapter, verses) = chapter_group.split_once(':')?;

        let chapter: usize = chapter.trim().parse().ok()?;

        if chapter == 0 {
            return None;
        }

        // El usuario escribe capítulo 1,
        // pero internamente es índice 0.
        let chapter_index = chapter - 1;

        for verse_group in verses.split(',') {
            let verse_group = verse_group.trim();

            if verse_group.is_empty() {
                return None;
            }

            if let Some((start, end)) = verse_group.split_once('-') {
                let start: usize = start.trim().parse().ok()?;
                let end: usize = end.trim().parse().ok()?;

                if start == 0 || end == 0 || start > end {
                    return None;
                }

                // ..= incluye también el último versículo.
                for verse in start..=end {
                    result.push([book_index, chapter_index, verse - 1]);
                }
            } else {
                let verse: usize = verse_group.parse().ok()?;

                if verse == 0 {
                    return None;
                }

                result.push([book_index, chapter_index, verse - 1]);
            }
        }
    }

    Some(result)
}

pub fn selection_to_string(
    selection: &VerseRange,
    bible: &[(String, Vec<Chapter>)],
) -> Option<String> {
    let first_sel = selection.first()?;

    let book = first_sel[0];

    let mut text = bible[book].0.clone();

    let mut current_chapter = first_sel[1];
    let mut first_verse = first_sel[2];
    let mut last_verse = first_sel[2];

    for sel in selection.iter().skip(1) {
        let chapter = sel[1];
        let verse = sel[2];

        // Sigue siendo el mismo capítulo y el versículo es consecutivo
        if chapter == current_chapter && verse == last_verse + 1 {
            last_verse = verse;
            continue;
        }

        // Cerramos el rango anterior
        text += &format!(
            "{}{}:{}{}",
            if text == bible[book].0 { " " } else { "; " },
            current_chapter + 1,
            first_verse + 1,
            if first_verse != last_verse {
                format!("-{}", last_verse + 1)
            } else {
                String::new()
            }
        );

        // Comenzamos uno nuevo
        current_chapter = chapter;
        first_verse = verse;
        last_verse = verse;
    }

    // Cerramos el último rango
    text += &format!(
        "{}{}:{}{}",
        if text == bible[book].0 { " " } else { "; " },
        current_chapter + 1,
        first_verse + 1,
        if first_verse != last_verse {
            format!("-{}", last_verse + 1)
        } else {
            String::new()
        }
    );

    Some(text)
}

pub fn load_logo_path() -> Option<String> {
    let dir = Path::new("./assets/logo");

    if !dir.exists() {
        fs::create_dir_all(dir).ok()?;
        return None;
    }

    fs::read_dir(dir)
        .ok()?
        .filter_map(|res| res.ok().map(|entry| entry.path()))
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

    if !assets_dir.exists() {
        let _ = fs::create_dir_all(&assets_dir);
        return Vec::new();
    }

    let Ok(entries) = fs::read_dir(&assets_dir) else {
        return Vec::new();
    };

    entries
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
        .filter_map(|path| {
            let p = path.to_string_lossy().replace('\\', "/");

            fs::read(&path).ok().map(|bytes| (p, Arc::from(bytes)))
        })
        .collect()
}

// pub fn extract_verses(html: &str) -> Vec<String> {
//     let document = Html::parse_document(html);
//     // println!("html: {:#?}",document.tree);

//     let verse_selector = Selector::parse(".ver").unwrap();

//     document
//         .select(&verse_selector)
//         .map(|verse| verse.text().collect::<Vec<_>>().join("").trim().to_string())
//         .collect()
// }

pub fn extract_chapters(html: &str, map: &mut Vec<(String, Vec<Chapter>)>) {
    let document = Html::parse_document(html);

    let chapter_selector = Selector::parse("div.chapter").unwrap();
    let title_selector = Selector::parse("p.cn").unwrap();

    for chapter in document.select(&chapter_selector) {
        // let id = chapter.value().attr("id").unwrap_or_default().to_string();

        let title = chapter
            .select(&title_selector)
            .next()
            .map(element_text)
            .unwrap_or_default();

        // let is_it = title.eq("Mateo 2");

        // let number = match title
        //     .split(" ")
        //     .last()
        //     .map(|s| s.parse::<u8>().ok())
        //     .flatten()
        // {
        //     Some(n) => n,
        //     None => 0,
        // };

        let title = title
            .rsplit_once(' ')
            .map(|(before, _)| before)
            .unwrap_or(&title)
            .trim()
            .to_string();

        // Normalizar únicamente los spans ccust2 y sm
        let chapter_html = chapter.html();

        // let normalized_html = chapter_html
        //     .replace(r#"<span class="ccust2">"#, "")
        //     .replace(r#"<span class="sm">"#, "");

        // Eliminar los cierres correspondientes requiere hacerlo
        // sin afectar los demás spans, por lo que usamos regex.
        let re = regex::Regex::new(
            r#"<span class="(?:ccust2|sm)">(.*?)</span>"#
        ).unwrap();

        let normalized_html = re.replace_all(
            &chapter_html,
            "$1"
        );

        let normalized_document = Html::parse_fragment(&normalized_html);
        let normalized_chapter = normalized_document
            .select(&chapter_selector)
            .next()
            .unwrap();

        let verses = extract_verses_from_chapter(normalized_chapter);

        // if is_it {
        //     println!("Mateo2:");
        // }

        let chapter = Chapter { verses };

        if !title.is_empty() {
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
}

fn extract_verses_from_chapter(chapter: ElementRef<'_>) -> Vec<Verse> {
    let mut verses = Vec::new();
    let mut current_verse: Option<Verse> = None;


    for node in chapter.descendants() {
        // if is_it {
        //     println!("Value: {:#?}",node.value());
        // }
        // Detectamos el comienzo de un nuevo versículo.
        if let Some(element) = ElementRef::wrap(node) {
            if is_verse_marker(element) {
                if let Some(mut verse) = current_verse.take() {
                    verse.text = normalize_whitespace(&verse.text);

                    if !verse.text.is_empty() {
                        verses.push(verse);
                    }
                }

                let id = element.value().attr("id").unwrap_or_default().to_string();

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
    node.ancestors()
        .any(|ancestor| ElementRef::wrap(ancestor).is_some_and(is_verse_marker))
}

fn has_ignored_ancestor(node: NodeRef<'_, Node>) -> bool {
    node.ancestors().any(|ancestor| {
        let Some(element) = ElementRef::wrap(ancestor) else {
            return false;
        };

        let tag = element.value().name();

        if matches!(tag, "script" | "style" | "title" | "head") {
            return true;
        }

        element
            .value()
            .classes()
            .any(|class| matches!(class, "enref" | "fnref" | "xref" | "comma"))
    })
}

fn element_text(element: ElementRef<'_>) -> String {
    normalize_whitespace(&element.text().collect::<Vec<_>>().join(" "))
}

fn append_text(destination: &mut String, text: &str) {
    let text = text.trim();

    if text.is_empty() {
        return;
    }

    if !destination.is_empty() && needs_space(destination, text) {
        destination.push(' ');
    }

    destination.push_str(text);
}

fn needs_space(previous: &str, next: &str) -> bool {
    let Some(first) = next.chars().next() else {
        return false;
    };

    // No agregar espacio antes de puntuación.
    !matches!(first, '.' | ',' | ';' | ':' | '?' | '!' | '»' | ')' | ']')
        && !previous.ends_with('«')
        && !previous.ends_with('¿')
        && !previous.ends_with('¡')
        && !previous.ends_with('(')
}

fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
#[derive(Debug, Clone)]
pub struct Verse {
    id: String,
    number: u16,
    text: String,
}

impl Verse {
    // pub fn new(id: String, number: u16, text: String) -> Self {
    //     Self { id, number, text }
    // }
    // pub fn number(&self) -> u16 {
    //     self.number
    // }
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[derive(Debug, Clone)]
pub struct Chapter {
    // id: String,
    // number: u8,
    verses: Vec<Verse>,
}

impl Chapter {
    // pub fn new(id: String, number: u8, verses: Vec<Verse>) -> Self {
    //     Self { id, number, verses }
    // }
    // pub fn number(&self) -> u8 {
    //     self.number
    // }
    pub fn verses(&self) -> &Vec<Verse> {
        &self.verses
    }
}
