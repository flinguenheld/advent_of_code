#!/usr/bin/env bash

# INPUT="input_example.txt"
INPUT="input.txt"

SORTED=$(cat $INPUT | sort | uniq -c | sort)

ONE=$(echo "$SORTED" | tail -3 | awk '{print $2}' | paste -sd '*' | bc)
TWO=$(echo "$SORTED" | head -3 | awk '{print $2}' | paste -sd '*' | bc)

echo "first:  $ONE"
echo "second: $TWO"
