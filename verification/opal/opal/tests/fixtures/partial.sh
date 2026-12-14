#!/bin/sh
IFS= read -r request || exit 2
printf '{partial'
sleep 10
