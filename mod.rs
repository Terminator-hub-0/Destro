use std::{fs, io, path::Path};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InputKind { Text, Json, Pdf, WordDocument, Presentation, Spreadsheet, Image, Audio, Video, Unknown }

pub fn classify_path(path:impl AsRef<Path>)->InputKind {
    let ext=path.as_ref().extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "txt"|"md"|"rst"|"log"|"csv"|"tsv"|"html"|"htm"|"xml"|"toml"|"yaml"|"yml"|"rs"|"py"|"js"|"ts"|"c"|"cpp"|"h"|"java"|"sql" => InputKind::Text,
        "json" => InputKind::Json,
        "pdf" => InputKind::Pdf,
        "doc"|"docx"|"odt" => InputKind::WordDocument,
        "ppt"|"pptx"|"odp" => InputKind::Presentation,
        "xls"|"xlsx"|"ods" => InputKind::Spreadsheet,
        "png"|"jpg"|"jpeg"|"webp"|"gif"|"bmp"|"tif"|"tiff"|"heic" => InputKind::Image,
        "wav"|"mp3"|"m4a"|"flac"|"ogg"|"aac" => InputKind::Audio,
        "mp4"|"mov"|"mkv"|"webm"|"avi" => InputKind::Video,
        _ => InputKind::Unknown,
    }
}

/// Reads only text-like files, with a caller-supplied byte limit.
/// This does not parse PDF/DOCX or perform OCR/vision.
pub fn ingest_text_file(path:&Path,max_bytes:u64)->io::Result<String>{
    let meta=fs::metadata(path)?;
    if !meta.is_file(){return Err(io::Error::new(io::ErrorKind::InvalidInput,"path is not a regular file"));}
    if meta.len()>max_bytes{return Err(io::Error::new(io::ErrorKind::InvalidData,"file exceeds configured size limit"));}
    let kind=classify_path(path);
    if kind!=InputKind::Text && kind!=InputKind::Json {
        return Err(io::Error::new(io::ErrorKind::InvalidInput,"file type requires a dedicated parser or modality adapter"));
    }
    fs::read_to_string(path)
}
