use anyhow::{bail, Context, Result};
use lopdf::{Document, Object, ObjectId};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn run(dir: &Path, output: &Path) -> Result<()> {
    if !dir.is_dir() {
        bail!("'{}' n'est pas un dossier valide", dir.display());
    }

    let mut pdf_paths: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("Impossible de lire le dossier {}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .map(|ext| ext.to_ascii_lowercase() == "pdf")
                    .unwrap_or(false)
        })
        .collect();

    pdf_paths.sort();

    if pdf_paths.is_empty() {
        bail!("Aucun fichier PDF trouvé dans {}", dir.display());
    }

    println!("{} fichier(s) PDF trouvé(s) :", pdf_paths.len());
    for p in &pdf_paths {
        println!("  - {}", p.display());
    }

    let mut merged = merge_documents(&pdf_paths)?;
    merged
        .save(output)
        .with_context(|| format!("Impossible d'enregistrer {}", output.display()))?;

    println!("\nPDF fusionné créé : {}", output.display());
    Ok(())
}

fn merge_documents(paths: &[PathBuf]) -> Result<Document> {
    let mut max_id = 1;
    let mut documents_pages = BTreeMap::new();
    let mut documents_objects = BTreeMap::new();
    let mut document = Document::with_version("1.5");

    for path in paths {
        let mut doc = Document::load(path)
            .with_context(|| format!("Impossible de charger {}", path.display()))?;

        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        documents_pages.extend(
            doc.get_pages()
                .into_iter()
                .map(|(_, object_id)| (object_id, doc.get_object(object_id).unwrap().to_owned()))
                .collect::<BTreeMap<ObjectId, Object>>(),
        );
        documents_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects.iter() {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                catalog_object = Some((
                    catalog_object.map(|(id, _)| id).unwrap_or(*object_id),
                    object.clone(),
                ));
            }
            b"Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref old_object)) = pages_object {
                        if let Ok(old_dict) = old_object.as_dict() {
                            dictionary.extend(old_dict);
                        }
                    }
                    pages_object = Some((
                        pages_object.as_ref().map(|(id, _)| *id).unwrap_or(*object_id),
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            b"Page" => {}
            b"Outlines" => {}
            b"Outline" => {}
            _ => {
                document.objects.insert(*object_id, object.clone());
            }
        }
    }

    let pages_object = pages_object.context("Aucun objet 'Pages' trouvé (PDF invalide ?)")?;
    let catalog_object = catalog_object.context("Aucun objet 'Catalog' trouvé (PDF invalide ?)")?;

    for (object_id, object) in documents_pages.iter() {
        if let Ok(dictionary) = object.as_dict() {
            let mut dictionary = dictionary.clone();
            dictionary.set("Parent", pages_object.0);
            document.objects.insert(*object_id, Object::Dictionary(dictionary));
        }
    }

    if let Ok(dictionary) = pages_object.1.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Count", documents_pages.len() as u32);
        dictionary.set(
            "Kids",
            documents_pages
                .into_iter()
                .map(|(object_id, _)| Object::Reference(object_id))
                .collect::<Vec<_>>(),
        );
        document.objects.insert(pages_object.0, Object::Dictionary(dictionary));
    }

    if let Ok(dictionary) = catalog_object.1.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Pages", pages_object.0);
        dictionary.remove(b"Outlines");
        document.objects.insert(catalog_object.0, Object::Dictionary(dictionary));
    }

    document.trailer.set("Root", catalog_object.0);
    document.max_id = document.objects.len() as u32;
    document.renumber_objects();
    document.adjust_zero_pages();
    document.compress();

    Ok(document)
}