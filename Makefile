# ARA 659 — Etiquetador Automático
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara659 demo

serve: build
	./bin/ara659 serve

grafico: build
	./bin/ara659 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara659 grafico /tmp/grafico-659.svg
	diff assets/grafico.svg /tmp/grafico-659.svg
	./bin/ara659 demo > /dev/null
	./bin/ara659 etiquetar exemplo/arquivos.json > /dev/null
	./bin/ara659 glossario exemplo/arquivos.json > /dev/null

clean:
	cargo clean
