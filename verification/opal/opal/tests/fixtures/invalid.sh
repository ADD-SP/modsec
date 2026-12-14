#!/bin/sh
IFS= read -r request || exit 2
printf 'not-json\n'
