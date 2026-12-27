"""The style of the figures of the documentation, shared by the scripts which draw them.

The figures are SVG with a transparent background, dark text and one palette. The page
shows them as they are in its light scheme and inverts their lightness in its dark scheme
(`docs/stylesheets/figures.css`), so there is one file per figure. They are 3.5 inches
wide, which a phone shows without scaling, and two of them fit side by side on a desktop.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

#: The width of every figure in inches (336 CSS pixels).
WIDTH = 3.5

#: The text, axes and neutral marks.
INK = "#222222"
#: Grid lines and the marks of a reference.
MUTED = "#8a8a8a"
#: The palette of Okabe and Ito, which holds for the common colour blindnesses and keeps
#: its hues when the dark scheme inverts the lightness.
BLUE = "#0072b2"
SKY = "#56b4e9"
GREEN = "#009e73"
YELLOW = "#e69f00"
RED = "#d55e00"
PURPLE = "#cc79a7"
PALETTE = [BLUE, RED, GREEN, YELLOW, PURPLE, SKY]


def setup() -> Any:
    """Configure matplotlib for the figures and return its pyplot module."""
    import matplotlib

    matplotlib.use("svg")
    import matplotlib.pyplot as plt

    plt.rcParams.update(
        {
            # text stays text: small files, and the font of the reader
            "svg.fonttype": "none",
            # the ids of a figure do not change from run to run
            "svg.hashsalt": "efect",
            "font.family": "sans-serif",
            "font.sans-serif": ["DejaVu Sans", "Arial", "Helvetica"],
            "font.size": 8,
            "axes.titlesize": 8.5,
            "axes.titleweight": "bold",
            "axes.titlelocation": "left",
            "axes.labelsize": 8,
            "xtick.labelsize": 7.5,
            "ytick.labelsize": 7.5,
            "legend.fontsize": 7.5,
            "legend.frameon": False,
            "axes.spines.top": False,
            "axes.spines.right": False,
            "axes.linewidth": 0.6,
            "xtick.major.width": 0.6,
            "ytick.major.width": 0.6,
            "xtick.minor.width": 0.4,
            "ytick.minor.width": 0.4,
            "xtick.major.size": 2.5,
            "ytick.major.size": 2.5,
            "xtick.minor.size": 1.5,
            "ytick.minor.size": 1.5,
            "lines.linewidth": 1.2,
            "grid.linewidth": 0.4,
            "grid.color": MUTED,
            "grid.alpha": 0.35,
            "text.color": INK,
            "axes.edgecolor": INK,
            "axes.labelcolor": INK,
            "xtick.color": INK,
            "ytick.color": INK,
            "figure.constrained_layout.use": True,
        }
    )
    return plt


def save(figure: Any, path: Path) -> None:
    """Write a figure as SVG without the date and the version of its writer."""
    import matplotlib.pyplot as plt

    path.parent.mkdir(parents=True, exist_ok=True)
    figure.savefig(
        path, format="svg", transparent=True, metadata={"Date": None, "Creator": None}
    )
    plt.close(figure)
    # the lines of matplotlib end in spaces, which the repository does not keep, and its
    # paths have coordinates of six decimals, of which a screen shows two
    text = "\n".join(line.rstrip() for line in path.read_text().splitlines())
    text = re.sub(
        r'(?<= d=")[^"]*',
        lambda path: re.sub(
            r"-?\d+\.\d{3,}", lambda n: f"{float(n.group()):.2f}", path.group()
        ),
        text,
    )
    path.write_text(text + "\n")
