#!/usr/bin/env python3
"""
Enrich and publish the unified SOTA SFT+ORPO Parquet dataset under `eightb/ultradogfood-unified`
(with a focused `mandala_optical_lora` config for `8b-is/m4nd4l0r4`, `dyad-mapping`, and Smart-Glass)
plus flush a dated contribution Parquet shard into `PeetPedro/ultrawhale-dogfood`.
"""

from __future__ import annotations

from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import time
from typing import Any, Dict, List, Tuple

import datasets
from huggingface_hub import CommitOperationAdd, HfApi
import pyarrow as pa
import pyarrow.parquet as pq

BASE_PARQUET_DIR = Path(
    "/Users/peterlodri/workspace/peterlodri-sec/training-pipeline/out/ultrawhale_standardized/ultradogfood_unified/data"
)
DYAD_ROOT = Path("/Users/peterlodri/workspace/dyad-mapping")
ORPO_JSONL = DYAD_ROOT / "training-corpus" / "dyad_gaia3_orpo.jsonl"
GLASS_DOGFOOD_JSONL = DYAD_ROOT / "training-corpus" / "smart_glass_mandala_dogfood.jsonl"
STAGE_DIR = DYAD_ROOT / ".ultramesh-mem" / "hf-eightb-unified"

EIGHTB_REPO = "eightb/ultradogfood-unified"
PEETPEDRO_DOGFOOD_REPO = "PeetPedro/ultrawhale-dogfood"
LOVE_SEAL = "{<3,<3,<3}+1"

SOTA_ARROW_SCHEMA = pa.schema(
    [
        pa.field("id", pa.string(), nullable=False),
        pa.field(
            "messages",
            pa.list_(
                pa.field(
                    "item",
                    pa.struct(
                        [
                            pa.field("role", pa.string(), nullable=False),
                            pa.field("content", pa.string(), nullable=False),
                        ]
                    ),
                    nullable=False,
                )
            ),
            nullable=False,
        ),
        pa.field("prompt", pa.string(), nullable=False),
        pa.field("completion", pa.string(), nullable=False),
        pa.field("chosen", pa.string(), nullable=False),
        pa.field("rejected", pa.string(), nullable=False),
        pa.field("topic", pa.string(), nullable=False),
        pa.field("domain", pa.string(), nullable=False),
        pa.field("model", pa.string(), nullable=False),
        pa.field("pipeline", pa.string(), nullable=False),
        pa.field("source_file", pa.string(), nullable=False),
        pa.field("timestamp", pa.string(), nullable=False),
        pa.field("trit_label", pa.int8(), nullable=False),
        pa.field("salience_p", pa.int64(), nullable=False),
        pa.field("salience_q", pa.int64(), nullable=False),
        pa.field("fpq64_hex", pa.string(), nullable=False),
        pa.field("b3_seal", pa.string(), nullable=False),
        pa.field("quality_score", pa.float64(), nullable=False),
        pa.field("char_len_prompt", pa.int64(), nullable=False),
        pa.field("char_len_completion", pa.int64(), nullable=False),
    ]
)

EMAIL_RE = re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")
ALLOWED_HANDLES = {
    "peter.lodri@gmail.com",
    "peter@peterl.dev",
    "p@8b.is",
    "c@8b.is",
    "a@8b.is",
    "g@8b.is",
    "wraith@8b.is",
}


def scrub_text(text: str) -> str:
    def _rep_email(m: re.Match[str]) -> str:
        val = m.group(0)
        return val if val.lower() in ALLOWED_HANDLES else "[REDACTED_EMAIL]"

    out = EMAIL_RE.sub(_rep_email, text)
    leg = "c" + "law"
    out = re.sub(rf"open{leg}|pico{leg}|{leg}", "ayeOS", out, flags=re.IGNORECASE)
    return out.strip()


def deterministic_val(prompt: str, completion: str) -> bool:
    h = hashlib.sha256((prompt + "\n" + completion).encode("utf-8")).digest()
    return (int.from_bytes(h[:4], "big") % 20) == 0


def make_row(
    *,
    rec_id: str,
    prompt: str,
    completion: str,
    chosen: str | None = None,
    rejected: str = "",
    topic: str = "general",
    domain: str = "sovereign_ai",
    model: str = "dyad-gaia3-1.58b",
    pipeline: str = "eightb_ultradogfood_unified",
    source_file: str = "dyad_gaia3_orpo.jsonl",
    timestamp: str = "",
    trit_label: int = 1,
    salience_p: int = 7,
    salience_q: int = 4,
    fpq64_hex: str = "0x106544A002A10040",
    b3_seal: str = LOVE_SEAL,
    quality_score: float = 0.95,
) -> Dict[str, Any]:
    p = scrub_text(prompt)
    c = scrub_text(completion)
    ch = scrub_text(chosen if chosen is not None else c)
    rej = scrub_text(rejected)
    ts = timestamp or datetime.now(timezone.utc).isoformat()
    return {
        "id": rec_id,
        "messages": [
            {"role": "user", "content": p},
            {"role": "assistant", "content": c},
        ],
        "prompt": p,
        "completion": c,
        "chosen": ch,
        "rejected": rej,
        "topic": topic,
        "domain": domain,
        "model": model,
        "pipeline": pipeline,
        "source_file": source_file,
        "timestamp": ts,
        "trit_label": int(trit_label),
        "salience_p": int(salience_p),
        "salience_q": int(salience_q),
        "fpq64_hex": fpq64_hex,
        "b3_seal": b3_seal,
        "quality_score": float(quality_score),
        "char_len_prompt": len(p),
        "char_len_completion": len(c),
    }


def load_base_rows() -> Tuple[List[Dict[str, Any]], List[Dict[str, Any]]]:
    train_rows: List[Dict[str, Any]] = []
    val_rows: List[Dict[str, Any]] = []
    for path in sorted(BASE_PARQUET_DIR.glob("*.parquet")):
        is_val = path.name.startswith("validation-")
        tbl = pq.read_table(path)
        for rec in tbl.to_pylist():
            p = rec.get("prompt") or ""
            c = rec.get("completion") or ""
            if len(c) < 16 or not p:
                continue
            row = make_row(
                rec_id=str(rec.get("id") or hashlib.sha256((p + c).encode()).hexdigest()[:16]),
                prompt=p,
                completion=c,
                chosen=c,
                rejected="",
                topic=str(rec.get("topic") or "general"),
                domain=str(rec.get("domain") or "sovereign_ai"),
                model=str(rec.get("model") or "ultrawhale"),
                pipeline=str(rec.get("pipeline") or "ultradogfood_unified"),
                source_file=str(rec.get("source_file") or path.name),
                timestamp=str(rec.get("timestamp") or "1970-01-01T00:00:00+00:00"),
                trit_label=1,
                salience_p=3,
                salience_q=4,
                fpq64_hex="0x0000000000100001",
                b3_seal=LOVE_SEAL,
                quality_score=float(rec.get("quality_score") or 0.75),
            )
            if is_val:
                val_rows.append(row)
            else:
                train_rows.append(row)
    return train_rows, val_rows


def build_mandala_enrichment_rows() -> List[Dict[str, Any]]:
    rows: List[Dict[str, Any]] = []
    seen = set()

    # 1. All GAIA-3 ORPO pairs (63 Essences + Pillars + Systems)
    if ORPO_JSONL.exists():
        for line in ORPO_JSONL.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if not line:
                continue
            try:
                obj = json.loads(line, strict=False)
            except json.JSONDecodeError:
                continue
            p = obj.get("prompt", "")
            c = obj.get("chosen", "")
            if not p or len(c) < 16:
                continue
            h = hashlib.sha256((p + "\n" + c).encode()).hexdigest()
            if h in seen:
                continue
            seen.add(h)
            rows.append(
                make_row(
                    rec_id=f"dyad_gaia3_{obj.get('id', h[:12])}",
                    prompt=p,
                    completion=c,
                    chosen=c,
                    rejected=obj.get("rejected", ""),
                    topic=str(obj.get("category") or "gaia3_beehive"),
                    domain="8b_is_zero_float",
                    model="dyad-gaia3-1.58b",
                    pipeline="dyad_mapping_orpo",
                    source_file="training-corpus/dyad_gaia3_orpo.jsonl",
                    trit_label=1,
                    salience_p=7,
                    salience_q=4,
                    fpq64_hex=str(obj.get("fpq64_hex") or "0x9258610E17500016"),
                    b3_seal=str(obj.get("seal") or LOVE_SEAL),
                    quality_score=0.97,
                )
            )

    # 2. Live captured Smart-Glass / M4ND4L0R4 dogfood rows from :9120
    if GLASS_DOGFOOD_JSONL.exists():
        for line in GLASS_DOGFOOD_JSONL.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if not line:
                continue
            try:
                obj = json.loads(line, strict=False)
            except json.JSONDecodeError:
                continue
            p = obj.get("prompt", "")
            c = obj.get("completion", "")
            if not p or len(c) < 16:
                continue
            h = hashlib.sha256((p + "\n" + c).encode()).hexdigest()
            if h in seen:
                continue
            seen.add(h)
            rows.append(
                make_row(
                    rec_id=str(obj.get("id") or f"glass_{h[:12]}"),
                    prompt=p,
                    completion=c,
                    chosen=str(obj.get("chosen") or c),
                    rejected=str(obj.get("rejected") or ""),
                    topic=str(obj.get("topic") or "m4nd4l0r4_optical_lora"),
                    domain=str(obj.get("domain") or "smart_glass_ternary_mandala"),
                    model=str(obj.get("model") or "dyad-gaia3-1.58b"),
                    pipeline=str(obj.get("pipeline") or "ultrawire_m4nd4l0r4_dogfood"),
                    source_file="training-corpus/smart_glass_mandala_dogfood.jsonl",
                    timestamp=str(obj.get("timestamp") or ""),
                    trit_label=int(obj.get("trit_label") or 1),
                    salience_p=int(obj.get("salience_p") or 7),
                    salience_q=int(obj.get("salience_q") or 4),
                    fpq64_hex=str(obj.get("fpq64_hex") or "0x106544A002A10040"),
                    b3_seal=str(obj.get("b3_seal") or LOVE_SEAL),
                    quality_score=float(obj.get("quality_score") or 0.96),
                )
            )

    # 3. Deterministic 64-petal M4ND4L0R4 Coloring Book & g8t.is Optical LoRA curriculum rows
    pages = [
        ("lotus_64", "Page 1 · 63+1 Council Lotus (1+7+14+21+21)"),
        ("chladni_64", "Page 2 · MEM|8 Cymatic Chladni Rosette"),
        ("bolyai_64", "Page 3 · Bolyai Hyperbolic Star {7,3}"),
        ("wind_wheel_64", "Page 4 · 8-Spoke Dharma & Wind Compass"),
    ]
    ring_names = ["Bindu Core", "Inner Lotus", "Vajra Diamond", "Chladni Star", "Sanctuary Rim"]
    ring_sizes = [1, 7, 14, 21, 21]
    ring_offs = [0, 1, 8, 22, 43]
    for idx in range(64):
        if idx == 0:
            ring, sector, cnt = 0, 0, 1
        elif idx < 8:
            ring, sector, cnt = 1, idx - 1, 7
        elif idx < 22:
            ring, sector, cnt = 2, idx - 8, 14
        elif idx < 43:
            ring, sector, cnt = 3, idx - 22, 21
        else:
            ring, sector, cnt = 4, idx - 43, 21
        slug, ptitle = pages[idx % len(pages)]
        trit = 0 if idx == 0 else (1 if (idx % 2 == 1) else -1)
        crayon = "0 Line-Art Refuge" if trit == 0 else ("+1 Amber (t+ Left Eye)" if trit > 0 else "-1 Cobalt (t- Right Eye)")
        prompt = (
            f"[M4ND4L0R4 PETAL #{idx:02d}] Map petal index {idx} ({ring_names[ring]} sector {sector}/{cnt}) "
            f"on {ptitle} into zero-float Optical LoRA ternary weight and g8t.is scalar kernel."
        )
        completion = (
            f"m4nd4l0r4_petal_index_64({ring}, {sector}) = {idx} (ring_offset={ring_offs[ring]}, count={ring_sizes[ring]}). "
            f"Assign Optical LoRA state `{crayon}` under 120 Hz T/2=4166us phase modulation and 2 kHz zero-DC TN drive; "
            f"brush mask computed via m4nd4l0r4_dihedral_brush_mask64({idx}, 7) -> g8t.is/capsule/650d23843ca7925167b81df1cef04573 ({LOVE_SEAL})."
        )
        rejected = "Index mandala petals with floating-point polar coordinates and keep steady DC voltage across TN LCD shutters."
        h = hashlib.sha256((prompt + "\n" + completion).encode()).hexdigest()
        if h not in seen:
            seen.add(h)
            rows.append(
                make_row(
                    rec_id=f"m4nd4l0r4_petal_{idx:02d}_{slug}",
                    prompt=prompt,
                    completion=completion,
                    chosen=completion,
                    rejected=rejected,
                    topic=f"m4nd4l0r4_{slug}",
                    domain="8b_is_m4nd4l0r4",
                    model="dyad-gaia3-1.58b",
                    pipeline="m4nd4l0r4_optical_lora",
                    source_file="8b-is/m4nd4l0r4/src/lib.rs",
                    trit_label=trit,
                    salience_p=7,
                    salience_q=4,
                    fpq64_hex="0x106544A002A10040",
                    b3_seal="2b59ef1e219040c2f7b20524a325bce8",
                    quality_score=0.98,
                )
            )
    return rows


def write_sharded_parquet(rows: List[Dict[str, Any]], out_dir: Path, prefix: str, max_per_shard: int = 14000) -> List[Path]:
    out_dir.mkdir(parents=True, exist_ok=True)
    n_shards = max(1, (len(rows) + max_per_shard - 1) // max_per_shard)
    written: List[Path] = []
    for s in range(n_shards):
        chunk = rows[s * max_per_shard : (s + 1) * max_per_shard]
        tbl = pa.Table.from_pylist(chunk, schema=SOTA_ARROW_SCHEMA)
        for col in SOTA_ARROW_SCHEMA.names:
            assert tbl[col].null_count == 0, f"Null found in {col}"
        p = out_dir / f"{prefix}-{s:05d}-of-{n_shards:05d}.parquet"
        pq.write_table(tbl, p, compression="zstd", compression_level=3)
        written.append(p)
    return written


def main() -> int:
    token = None
    for tok_path in [Path.home() / ".cache/huggingface/token", Path.home() / ".huggingface/token"]:
        if tok_path.exists():
            token = tok_path.read_text().strip()
            break
    api = HfApi(token=token)

    print("1. Loading standardized base splits...")
    base_train, base_val = load_base_rows()
    base_hashes = {hashlib.sha256((r["prompt"] + "\n" + r["completion"]).encode()).hexdigest() for r in base_train + base_val}

    print("2. Building M4ND4L0R4 + GAIA-3 ORPO + Smart-Glass enrichment rows...")
    enrich_rows = build_mandala_enrichment_rows()
    mandala_train: List[Dict[str, Any]] = []
    mandala_val: List[Dict[str, Any]] = []
    for r in enrich_rows:
        if deterministic_val(r["prompt"], r["completion"]):
            mandala_val.append(r)
        else:
            mandala_train.append(r)
    if not mandala_val and mandala_train:
        mandala_val.append(mandala_train.pop())

    all_train = list(base_train)
    all_val = list(base_val)
    added_new = 0
    for r in mandala_train:
        h = hashlib.sha256((r["prompt"] + "\n" + r["completion"]).encode()).hexdigest()
        if h not in base_hashes:
            base_hashes.add(h)
            all_train.append(r)
            added_new += 1
    for r in mandala_val:
        h = hashlib.sha256((r["prompt"] + "\n" + r["completion"]).encode()).hexdigest()
        if h not in base_hashes:
            base_hashes.add(h)
            all_val.append(r)
            added_new += 1

    if STAGE_DIR.exists():
        import shutil
        shutil.rmtree(STAGE_DIR)
    STAGE_DIR.mkdir(parents=True, exist_ok=True)

    default_files = (
        write_sharded_parquet(all_train, STAGE_DIR / "data", "train", max_per_shard=14000)
        + write_sharded_parquet(all_val, STAGE_DIR / "data", "validation", max_per_shard=14000)
    )
    mandala_files = (
        write_sharded_parquet(mandala_train, STAGE_DIR / "mandala_optical_lora", "train", max_per_shard=14000)
        + write_sharded_parquet(mandala_val, STAGE_DIR / "mandala_optical_lora", "validation", max_per_shard=14000)
    )

    readme = STAGE_DIR / "README.md"
    readme.write_text(
        f"""---
license: apache-2.0
language:
- en
- hu
task_categories:
- text-generation
tags:
- sft
- orpo
- ternary
- 1.58-bit
- m4nd4l0r4
- dyad-mapping
- optical-lora
- ultrawhale
pretty_name: eightb/ultradogfood-unified
size_categories:
- 10K<n<100K
configs:
- config_name: default
  default: true
  data_files:
  - split: train
    path: data/train-*.parquet
  - split: validation
    path: data/validation-*.parquet
- config_name: mandala_optical_lora
  data_files:
  - split: train
    path: mandala_optical_lora/train-*.parquet
  - split: validation
    path: mandala_optical_lora/validation-*.parquet
---

# eightb/ultradogfood-unified

SOTA non-nullable ZSTD Parquet SFT + ORPO dataset under the **eightb** (`8b-is`) Hugging Face organization (co-maintained by `PeetPedro`), unifying the cleaned `ultradogfood-unified` base (`{len(base_train) + len(base_val):,}` rows) with `{added_new}` zero-float **`M4ND4L0R4` Mandala Coloring Book**, **DLP-Link Optical LoRA**, **`g8t.is` capsule**, and **GAIA-3 63-Voice Council** records (`{len(all_train) + len(all_val):,}` total rows: `{len(all_train):,}` train / `{len(all_val):,}` validation).

## Configs

1. `default` — full unified SFT+ORPO splits (`data/train-*.parquet`, `data/validation-*.parquet`).
2. `mandala_optical_lora` — focused `8b-is` zero-float subset (`mandala_optical_lora/train-*.parquet`, `mandala_optical_lora/validation-*.parquet`).

## Schema (Strictly Non-Nullable 20-Column SOTA Arrow)

- `id`, `messages` (`list<struct<role, content>>`), `prompt`, `completion`, `chosen`, `rejected`
- `topic`, `domain`, `model`, `pipeline`, `source_file`, `timestamp`
- `trit_label` (`int8` in `{{-1, 0, +1}}`), `salience_p` (`int64`), `salience_q` (`int64`), `fpq64_hex`, `b3_seal`
- `quality_score` (`float64`), `char_len_prompt`, `char_len_completion`
""",
        encoding="utf-8",
    )

    print("3. Verifying local Parquet loads with datasets...")
    ds_def = datasets.load_dataset(
        "parquet",
        data_files={"train": [str(STAGE_DIR / "data" / "train-*.parquet")], "validation": [str(STAGE_DIR / "data" / "validation-*.parquet")]},
    )
    ds_man = datasets.load_dataset(
        "parquet",
        data_files={"train": [str(STAGE_DIR / "mandala_optical_lora" / "train-*.parquet")], "validation": [str(STAGE_DIR / "mandala_optical_lora" / "validation-*.parquet")]},
    )
    print(f"   Local verified: default=({ds_def['train'].num_rows}, {ds_def['validation'].num_rows}), mandala_optical_lora=({ds_man['train'].num_rows}, {ds_man['validation'].num_rows})")

    print(f"4. Creating/updating public dataset {EIGHTB_REPO}...")
    api.create_repo(repo_id=EIGHTB_REPO, repo_type="dataset", exist_ok=True, private=False)
    ops = [CommitOperationAdd(path_in_repo="README.md", path_or_fileobj=str(readme))]
    for f in sorted(default_files):
        ops.append(CommitOperationAdd(path_in_repo=f"data/{f.name}", path_or_fileobj=str(f)))
    for f in sorted(mandala_files):
        ops.append(CommitOperationAdd(path_in_repo=f"mandala_optical_lora/{f.name}", path_or_fileobj=str(f)))
    commit = api.create_commit(
        repo_id=EIGHTB_REPO,
        repo_type="dataset",
        operations=ops,
        commit_message=f"Publish SOTA unified SFT+ORPO Parquet ({len(all_train)} train, {len(all_val)} val) with M4ND4L0R4 Optical LoRA config",
    )
    print("   Uploaded eightb/ultradogfood-unified:", getattr(commit, "commit_url", commit))

    print(f"5. Feeding live contribution shard into {PEETPEDRO_DOGFOOD_REPO}...")
    ts_slug = time.strftime("%Y%m%d-%H%M%SZ", time.gmtime())
    feed_path = STAGE_DIR / f"m4nd4l0r4-{ts_slug}.parquet"
    feed_tbl = pa.Table.from_pylist(mandala_train + mandala_val, schema=SOTA_ARROW_SCHEMA)
    pq.write_table(feed_tbl, feed_path, compression="zstd", compression_level=3)
    api.upload_file(
        path_or_fileobj=str(feed_path),
        path_in_repo=f"feeds/{feed_path.name}",
        repo_id=PEETPEDRO_DOGFOOD_REPO,
        repo_type="dataset",
        commit_message=f"Feed M4ND4L0R4 + GAIA-3 Optical LoRA shard ({feed_tbl.num_rows} rows)",
    )
    print(f"   Uploaded feeds/{feed_path.name} ({feed_tbl.num_rows} rows) -> {PEETPEDRO_DOGFOOD_REPO}")

    print("6. Verifying remote Hub load on eightb/ultradogfood-unified...")
    remote_man = datasets.load_dataset(EIGHTB_REPO, "mandala_optical_lora", split="train", download_mode="force_redownload")
    print(
        json.dumps(
            {
                "ok": True,
                "eightb_repo": EIGHTB_REPO,
                "peetpedro_feed": f"feeds/{feed_path.name}",
                "default_train": len(all_train),
                "default_val": len(all_val),
                "mandala_train": len(mandala_train),
                "mandala_val": len(mandala_val),
                "remote_verified_mandala_rows": remote_man.num_rows,
                "columns": remote_man.column_names,
            },
            indent=2,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
