import argparse
import os
import subprocess
import sys
import venv
from pathlib import Path


ROOT = Path(__file__).resolve().parent
TORCH_PROFILES = {
    "cpu": (
        "https://download.pytorch.org/whl/cpu",
        ("torch==2.11.0+cpu", "torchvision==0.26.0+cpu"),
    ),
    "cu128": (
        "https://download.pytorch.org/whl/cu128",
        ("torch==2.11.0+cu128", "torchvision==0.26.0+cu128"),
    ),
}


def run(command, *, env=None):
    subprocess.run(command, cwd=ROOT, env=env, check=True)


def main():
    parser = argparse.ArgumentParser(
        description="Create the platform-specific Rust Photos AI environment."
    )
    parser.add_argument(
        "--torch-profile",
        choices=TORCH_PROFILES,
        default="cu128",
        help="Use the CUDA 12.8 build by default, or cpu if NVIDIA acceleration is not needed.",
    )
    parser.add_argument(
        "--download-birefnet",
        action="store_true",
        help="Download BiRefNet into models/.hf_cache for offline use.",
    )
    args = parser.parse_args()

    if sys.version_info < (3, 11):
        raise SystemExit("Python 3.11 or newer is required.")
    if sys.platform == "win32":
        env_dir = ROOT / ".venv-windows"
        python = env_dir / "Scripts" / "python.exe"
    elif sys.platform.startswith("linux"):
        env_dir = ROOT / ".venv-linux"
        python = env_dir / "bin" / "python"
    else:
        raise SystemExit("AI environment setup currently supports Windows and Linux.")

    if not python.is_file():
        if env_dir.exists():
            raise SystemExit(
                f"{env_dir} exists but has no Python interpreter; remove that incomplete "
                "environment and run this script again."
            )
        try:
            venv.EnvBuilder(with_pip=True).create(env_dir)
        except (OSError, subprocess.CalledProcessError) as error:
            if sys.platform.startswith("linux"):
                raise SystemExit(
                    f"Could not create the virtual environment: {error}\n"
                    "On Debian/Ubuntu, install the matching python3-venv package first."
                ) from error
            raise
    if not python.is_file():
        raise SystemExit(f"Could not create the virtual environment at {env_dir}.")

    index_url, torch_packages = TORCH_PROFILES[args.torch_profile]
    run(
        [
            str(python),
            "-m",
            "pip",
            "install",
            "--index-url",
            index_url,
            "--extra-index-url",
            "https://pypi.org/simple",
            *torch_packages,
        ]
    )
    run([str(python), "-m", "pip", "install", "-r", str(ROOT / "requirements-ai.txt")])

    if args.download_birefnet:
        hf_home = ROOT / "models" / ".hf_cache"
        env = os.environ.copy()
        env["HF_HOME"] = str(hf_home)
        env.pop("HF_HUB_OFFLINE", None)
        run(
            [
                str(python),
                "-c",
                "from huggingface_hub import snapshot_download; "
                "snapshot_download(repo_id='ZhengPeng7/BiRefNet')",
            ],
            env=env,
        )

    print(f"AI environment ready: {env_dir}")


if __name__ == "__main__":
    main()
