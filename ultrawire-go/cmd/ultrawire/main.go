package main

import (
	"context"
	"flag"
	"fmt"
	"log"
	"net/http"
	"os"
	"path/filepath"
	"time"

	ultrawire "github.com/peterlodri-sec/dyad-mapping/ultrawire-go"
)

func defaultDogfoodPath() string {
	repoTele := "/Users/peterlodri/workspace/dyad-mapping/.ultramesh-mem/agy-telemetry.jsonl"
	if _, err := os.Stat(filepath.Dir(repoTele)); err == nil {
		return repoTele
	}
	preferred := "/Users/peterlodri/workspace/peterlodri-sec/training-pipeline/data/agy_env_dogfood/stream.jsonl"
	if _, err := os.Stat(filepath.Dir(filepath.Dir(preferred))); err == nil {
		return preferred
	}
	return filepath.Join(os.TempDir(), "agy_env_dogfood.jsonl")
}

func defaultRepoRoot() string {
	candidates := []string{
		"/Users/peterlodri/workspace/dyad-mapping",
		".",
	}
	for _, c := range candidates {
		if _, err := os.Stat(filepath.Join(c, "essences.md")); err == nil {
			return c
		}
	}
	return "."
}

func defaultDyadBin() string {
	candidates := []string{
		"/Users/peterlodri/forge-workspace/target/release/dyad",
		"/Users/peterlodri/workspace/dyad-mapping/target/release/dyad",
	}
	for _, c := range candidates {
		if info, err := os.Stat(c); err == nil && !info.IsDir() {
			return c
		}
	}
	return ""
}

func main() {
	listenAddr := flag.String("listen", "0.0.0.0:9120", "HTTP/WebSocket listen address")
	dogfoodPath := flag.String("dogfood", defaultDogfoodPath(), "Path for AGY .jsonl telemetry")
	voice := flag.String("voice", "am_michael", "Default kokoro-tiny male preset (am_michael|am_adam|bm_george|bm_lewis)")
	repoRoot := flag.String("repo-root", defaultRepoRoot(), "Path to dyad-mapping diary repository")
	dyadBin := flag.String("dyad-bin", defaultDyadBin(), "Path to native Rust dyad CLI for GAIA-3 Beehive routing")
	ollamaURL := flag.String("ollama", "http://127.0.0.1:11434", "Ollama API base URL for foundation64k-v5 LLM and phonon:latest 24kHz TTS")
	llmModel := flag.String("llm-model", "gemma4:12b-nvfp4", "Open-weight Ollama chat model (gemma4:12b-nvfp4 or foundation64k-v5:latest)")
	ttsModel := flag.String("tts-model", "phonon:latest", "Open-weight Gradium Phonon-43.5M English TTS model")
	huTTSDir := flag.String("hu-tts-dir", "/tmp/agy-tts", "Path to sherpa-onnx + vits-piper-hu_HU-imre-medium neural Hungarian TTS")
	asrURL := flag.String("asr-url", "http://127.0.0.1:9122", "Pure-Rust Whisper edge HTTP base URL for /v1/transcribe")
	envEar := flag.Bool("env-ear", true, "Enable continuous local room microphone listening routed to Whisper ASR")
	ffmpegBin := flag.String("ffmpeg-bin", ultrawire.DefaultFFmpegBin, "Path to ffmpeg binary with avfoundation support")
	micInput := flag.String("mic-input", ":2", "AVFoundation audio input selector for continuous listening")
	probeOnly := flag.Bool("probe", false, "Print ULTRA-WIRE probe status + {<3,<3,<3}+1 envelope and exit")
	flag.Parse()

	snap := ultrawire.ProbeSnapshotAll()
	hermes := snap.Hermes
	mp := snap.MemPalace
	wa := snap.WaStream
	payload := fmt.Sprintf(
		"target=%s|voice=%s|hermes_9119=%t|hermes_pid=%s|mp_56708=%t|mp_mib=%d|wa_8797=%t",
		ultrawire.AndroidTarget, *voice, hermes.Port9119Open, hermes.PID, mp.Port56708Open, mp.SQLiteMiB, wa.Port8797Open,
	)
	env := ultrawire.PackGoEnvelope("probe", payload)

	if *probeOnly {
		fmt.Printf("ULTRA-WIRE Go Multiplexer (%s · target=%s · %s)\n", "rust+arm64-asm+golang", ultrawire.AndroidTarget, ultrawire.LoveSeal)
		fmt.Printf("  mempalace   : home=%t port_56708=%t sqlite_mib=%d id=%q\n", mp.HomeExists, mp.Port56708Open, mp.SQLiteMiB, mp.Identity)
		fmt.Printf("  hermes      : home=%t version=%s pid=%s sock=%t port_9119=%t\n", hermes.HomeExists, hermes.CodeVersion, hermes.PID, hermes.SocketExists, hermes.Port9119Open)
		fmt.Printf("  wa-stream   : port_8797=%t\n", wa.Port8797Open)
		fmt.Printf("  envelope    : %s\n", env)
		return
	}

	hub := ultrawire.NewHubWithSOTA(*voice, *dogfoodPath, *repoRoot, *dyadBin, *ollamaURL, *llmModel, *ttsModel, *asrURL)
	hub.SetHuTTSDir(*huTTSDir)
	watchCtx, watchCancel := context.WithCancel(context.Background())
	defer watchCancel()
	hub.StartIdleDreamWatcher(watchCtx, 3*time.Minute)
	if *envEar {
		hub.StartEnvironmentSentinel(watchCtx, *ffmpegBin, *micInput)
	}
	srv := &http.Server{
		Addr:              *listenAddr,
		Handler:           hub.Handler(),
		ReadHeaderTimeout: 5 * time.Second,
		IdleTimeout:       60 * time.Second,
	}
	log.Printf("ULTRA-WIRE Go listening on %s (mode=GAIA-3, target=%s, voice=%s, llm=%s, tts=%s+piper@24kHz, hu_tts=%s, asr=%s, dogfood=%s, seal=%s)",
		*listenAddr, ultrawire.AndroidTarget, *voice, *llmModel, *ttsModel, *huTTSDir, *asrURL, *dogfoodPath, ultrawire.LoveSeal)
	if err := srv.ListenAndServe(); err != nil {
		log.Fatalf("ultrawire server error: %v", err)
	}
}
