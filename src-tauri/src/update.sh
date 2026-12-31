# Runs beside the launcher while it changes to its new version: $1 its number, $2 where it lies, $3 the version from before, which lies
# where the new one was, $4 the mark that the new one makes once its page is there, $5 where the one from before is kept afterwards,
# $6 how long to wait for the mark (tenths of a second), $7 "quiet": nothing comes to the front (for tests).
if [ "$7" = quiet ]; then quiet="-g -j"; else quiet=""; fi
while /bin/kill -0 "$1" 2>/dev/null; do /bin/sleep 0.1; done
/usr/bin/open -n $quiet "$2"
k=0
while [ ! -e "$4" ] && [ "$k" -lt "$6" ]; do /bin/sleep 0.1; k=$((k + 1)); done
if [ -e "$4" ]; then
  # it is there: the one from before is kept, for whoever wants to go back
  /bin/rm -f "$4"
  /bin/mkdir -p "$(/usr/bin/dirname "$5")"
  [ -e "$5" ] && /bin/mv "$5" "$5.older"
  /bin/mv "$3" "$5" && /bin/rm -rf "$5.older"
else
  # it never came: the one from before takes its place again
  /usr/bin/pkill -f "^$2/Contents/MacOS/" 2>/dev/null
  /bin/sleep 0.5
  /bin/mv "$2" "$3.bad" && /bin/mv "$3" "$2" && /usr/bin/open -n $quiet "$2"
  /bin/rm -rf "$3.bad"
fi
/bin/rmdir "$(/usr/bin/dirname "$3")" 2>/dev/null
exit 0
