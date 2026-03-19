#!/usr/bin/env bash

green() {
	local text=$1
	printf "\x1b[1;92m$text\x1b[0m"
}

red() {
	local text=$1
	printf "\x1b[1;91m$text\x1b[0m"
}

run_test() {
	local cmd="$@"
	eval $cmd >/dev/null 2>&1
	if [ $? -eq 0 ]; then
		echo "$(green [pass])" $cmd
	else
		echo "$(red [fail])" $cmd
	fi
}

mkdir -p "tests/data"
test_file="tests/data/file.txt"

test_first_match_is_closest() {
		if [[ -e $test_file ]]; then
			rm $test_file
		fi
    echo "cats are the best" >> $test_file
    echo "sushi is delicious" >> $test_file

    out="$(cat $test_file | ssearch --query="food" --json)"

    top_match="$(echo "$out" | jq -r '.ordered[0]')"

    if [[ $top_match != "sushi is delicious" ]]; then
        return 1
    else
        return 0
    fi
}

main() {
	cargo install --path .
	
	run_test test_first_match_is_closest
}

main "$@"
