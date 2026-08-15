#!/bin/bash
set -e

dir="$1"
parent="$(dirname "$dir")"
name="$(basename "$dir")"
output="$parent/$name.pdf"

# Si le fichier existe déjà, on incrémente : name-1.pdf, name-2.pdf, ...
if [ -e "$output" ]; then
    i=1
    while [ -e "$parent/$name-$i.pdf" ]; do
        i=$((i + 1))
    done
    output="$parent/$name-$i.pdf"
fi

notify() {
    if command -v notify-send >/dev/null 2>&1; then
        notify-send "$@"
    fi
}

if pdfgarage merge "$dir" -o "$output"; then
    notify "PDF Garage" "PDF fusionné créé : $output" -i application-pdf
else
    notify "PDF Garage" "Échec de la fusion pour $dir" -u critical
fi