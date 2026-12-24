import os
import subprocess
import sys

from . import binary_path


def main() -> None:
    argv = [str(binary_path()), *sys.argv[1:]]
    if sys.platform == "win32":
        sys.exit(subprocess.call(argv))
    os.execv(argv[0], argv)


if __name__ == "__main__":
    main()
