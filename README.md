# ssearch

Semantic search is a small CLI utility for searching lines by semantic similarity.
The main priority is performance over accuracy.

The tool works by locally generating sentence embeddings for each line using model2vec, then searching vectory similarity to the user query using the sqlite-vec extension.

The embedding model is about 45MB, which is downloaded during the first run.
After that, no network calls are made again.

## Example

```sh
echo "cats are great" >> file.txt
echo "sushi is delicious" >> file.txt

cat file.txt | ssearch --query "food" --json
```

This will return "sushi is delicious" as the first item.

By default, `ssearch` opens a terminal UI for entering your search:

```
cat file.txt | ssearch
```

[basic example](images/basic-example.png)

## Install

Homebrew

```sh
brew install basictofu/tap/ssearch
```

Cargo

```sh
cargo install ssearch-cli
```
