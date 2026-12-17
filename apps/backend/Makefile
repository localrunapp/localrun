.PHONY: install test lint format run clean

install:
	uv sync

test:
	uv run pytest

lint:
	uv run ruff check .

format:
	uv run ruff format .

run:
	uv run python main.py

clean:
	find . -type d -name __pycache__ -exec rm -rf {} +
