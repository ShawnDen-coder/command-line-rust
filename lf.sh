find . -type f \( -name "*.txt" -o -name "*.out" \) | while read file; do
    sed -i 's/\r$//' "$file"
done