# 새들의 낙원 (bird-paradise)
초록 모자를 쓴 노란 새 노랑이가 네 개의 섬(네 계절, 구름봉, 불꽃산, 초승달)을 날아다니는 모험 게임. 다섯 번째 낙원 섬은 새 100종이 먹고 놀고 자며 사는, 임무 없이 쉬는 섬입니다. 외부 게임 엔진 없이 Rust 코드로 만들었습니다.

- `src/island.rs` 섬 만들기(높낮이, 침식, 강, 나무, 색, 그늘), `src/isle.rs` 섬마다 다른 친구와 자리, `src/game.rs` 비행과 모험, `src/flyer.rs` 새의 몸짓, `src/model.rs`·`src/style.rs` 새 모델과 꾸미기, `src/mesh.rs` 나무와 둥지, `src/shaders.rs` 그래픽카드용 코드(GLSL), `src/lib.rs` 그리기, `src/sound.rs` 소리
- `web/index.html` 화면·소리·손가락을 Rust 에 이어 주는 연결선
- `android/` 안드로이드 껍데기 (인터넷 권한 없음)
- `src/species.rs` 새 100종의 이름, 인사말, 모습 (앞의 40종은 섬마다 10종, 모두 낙원 섬에 산다), `src/eden.rs` 낙원 섬 새들의 하루, `src/isle.rs` 섬마다 다른 빛깔과 날씨
- `ci/smoke.mjs` 자동 조종으로 이야기를 끝까지 돌려 보는 검사. 빌드할 때마다 실행합니다

main 에 올리면 GitHub Actions 가 빌드해 **Releases** 에 `bird-paradise.apk` 를 올립니다.
글꼴: Jua (SIL OFL 1.1, `LICENSE-Jua.txt`)
