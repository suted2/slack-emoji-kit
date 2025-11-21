// src/App.jsx
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import "./App.css";

function App() {
  // 상태 관리
  const [status, setStatus] = useState("");
  const [gifDelay, setGifDelay] = useState(100);

  // --- 기능 1: 이미지 최적화 ---
  async function handleResize() {
    try {
      // 1. 파일 선택창 열기
      const selected = await open({
        multiple: false,
        filters: [{ name: 'Image', extensions: ['png', 'jpg', 'jpeg'] }]
      });
      
      if (!selected) return; // 취소함

      setStatus("⏳ 변환 중...");
      
      // 2. Rust 함수 호출 (경로와 최대 크기 전달)
      const resultPath = await invoke("resize_image", { 
        filePath: selected, 
        maxSize: 128 // 슬랙 이모지 권장 사이즈
      });
      
      setStatus(`✅ 성공! 저장됨: ${resultPath}`);
    } catch (error) {
      setStatus(`❌ 에러: ${error}`);
    }
  }

  // --- 기능 2: GIF 만들기 ---
  async function handleMakeGif() {
    try {
      // 1. 여러 이미지 선택
      const selected = await open({
        multiple: true,
        filters: [{ name: 'Images', extensions: ['png', 'jpg'] }]
      });

      if (!selected || selected.length === 0) return;

      setStatus("⏳ GIF 굽는 중...");

      // 2. Rust 함수 호출
      const resultPath = await invoke("create_gif", {
        filePaths: selected,
        delayMs: parseInt(gifDelay) // 딜레이 시간
      });

      setStatus(`✅ GIF 생성 완료!: ${resultPath}`);
    } catch (error) {
      setStatus(`❌ 에러: ${error}`);
    }
  }

  return (
    <div className="container">
      <h1>🎨 Slack Emoji Kit</h1>
      <p>팀원을 위한 초간단 이모지 생성기</p>

      {/* 카드 1: 리사이저 */}
      <div className="card">
        <h2>📏 이미지 리사이저</h2>
        <p>큰 이미지를 슬랙용(128px)으로 줄여줍니다.</p>
        <button onClick={handleResize}>이미지 선택 & 변환</button>
      </div>

      {/* 카드 2: GIF 생성기 */}
      <div className="card">
        <h2>🎬 움직이는 GIF 만들기</h2>
        <p>연속된 이미지를 선택해서 움짤로 만듭니다.</p>
        <div style={{marginBottom: "10px"}}>
          <label>속도 (ms): </label>
          <input 
            type="number" 
            value={gifDelay} 
            onChange={(e) => setGifDelay(e.target.value)} 
          />
        </div>
        <button className="secondary" onClick={handleMakeGif}>이미지 여러 개 선택 (Shift+클릭)</button>
      </div>

      {/* 결과 로그 창 */}
      <div className="log">
        {status}
      </div>
    </div>
  );
}

export default App;     