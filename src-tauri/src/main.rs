// src-tauri/src/main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs::File;
use std::path::PathBuf;
use image::{GenericImageView, ImageFormat}; // 이미지 처리
use image::io::Reader as ImageReader;

// --- 1. 이미지 리사이즈 (슬랙 최적화) ---
#[tauri::command]
fn resize_image(file_path: String, max_size: u32) -> Result<String, String> {
    // 파일 열기
    let img = ImageReader::open(&file_path)
        .map_err(|e| format!("파일을 열 수 없습니다: {}", e))?
        .decode()
        .map_err(|e| format!("이미지 디코딩 실패: {}", e))?;

    // 비율 유지하며 리사이징
    let resized = img.resize(max_size, max_size, image::imageops::FilterType::Lanczos3);

    // 저장 경로 생성 (원본_resized.png)
    let path_buf = PathBuf::from(&file_path);
    let parent = path_buf.parent().unwrap();
    let file_stem = path_buf.file_stem().unwrap().to_string_lossy();
    let output_path = parent.join(format!("{}_slack.png", file_stem));

    // 저장
    resized.save_with_format(&output_path, ImageFormat::Png)
        .map_err(|e| format!("저장 실패: {}", e))?;

    Ok(output_path.to_string_lossy().into_owned())
}

// --- 2. 움짤(GIF) 생성 ---
#[tauri::command]
fn create_gif(file_paths: Vec<String>, delay_ms: u16) -> Result<String, String> {
    if file_paths.is_empty() {
        return Err("이미지가 선택되지 않았습니다.".to_string());
    }

    // 첫 번째 이미지를 기준으로 저장 경로와 크기 설정
    let first_path = PathBuf::from(&file_paths[0]);
    let parent = first_path.parent().unwrap();
    let output_path = parent.join("slack_emoji_animated.gif");
    let file_out = File::create(&output_path).map_err(|e| e.to_string())?;

    // 첫 이미지 로드하여 크기 확인
    let first_img = image::open(&first_path).map_err(|e| e.to_string())?;
    let (width, height) = first_img.dimensions();

    // GIF 인코더 설정
    let mut encoder = gif::Encoder::new(file_out, width as u16, height as u16, &[])
        .map_err(|e| e.to_string())?;
    encoder.set_repeat(gif::Repeat::Infinite).map_err(|e| e.to_string())?;

    // 각 이미지를 프레임으로 변환
    for path in file_paths {
        let img = image::open(&path).map_err(|e| format!("이미지 로드 실패 ({}): {}", path, e))?;
        
        // 모든 이미지를 첫 번째 이미지 크기로 강제 리사이징 (GIF 깨짐 방지)
        let resized = img.resize_exact(width, height, image::imageops::FilterType::Lanczos3);
        let mut rgba = resized.to_rgba8(); // RGBA 데이터 추출

        // 프레임 생성 (delay 단위: 10ms)
        let frame = gif::Frame::from_rgba_speed(
            width as u16,
            height as u16,
            &mut rgba,
            (delay_ms / 10) as i32
        );
        
        encoder.write_frame(&frame).map_err(|e| format!("GIF 프레임 쓰기 실패: {}", e))?;
    }

    Ok(output_path.to_string_lossy().into_owned())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![resize_image, create_gif])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}