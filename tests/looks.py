"""Which lines for the shell Right Hand lets through without asking: those that only look, and none that could do more. Used by tests/looks.sh."""
import re, shlex, sys
src = open(sys.argv[1]).read()
exec(src[src.index("# Commands of `hand` that only look"):src.index("def doing(")])
YES = r'''hand windows
hand tree --id 12 --compact
hand tree --id 12 --match "Save as; rm" --max 5
hand windows; hand tree --title 'My notes' | head -20
hand shot --id 5 && hand text --id 5 2>&1 | grep -i "total" | wc -l
W=$(hand find --title "Untitled 1" --timeout 10); hand tree --id "$W" --compact
W="$(hand find --app mousepad)" && hand shot --id $W
hand page --match price 2>/dev/null | tail -n 5
echo "now:"; hand wait --id 4 --text Done --timeout 5; hand end
hand look --id 4 --marks | sort -u
hand text --id 4 | cut -d: -f2 | uniq -c
sleep 1; hand windows
hand windows
hand shot'''.split("\n") + ["hand windows\nhand shot", "\nhand windows &&\n  hand tree --id 3\n"]
NO = r'''hand click --id 5 --match Save
hand windows; hand click --id 5 --match Save
hand shot --out /tmp/a.png
hand shot --id 4 --mark 1,2,3,4=hi --show
hand look --id 4 --name 3=Save
hand page https://example.org
hand page --into Search --type words
hand notes --id 4 --add x
hand begin
hand windows > list.txt
hand windows >> ~/.bashrc
hand windows | tee list.txt
hand windows | sort -o list.txt
hand windows | sort --output=list.txt
hand windows | grep x .netrc
hand windows | grep -f words
hand windows | grep -r x
hand windows | grep -e x .netrc
hand windows | head secret.txt
hand windows | xargs rm
hand windows | sh
hand windows & rm x
hand windows |& sh
hand windows || rm x
hand tree --id $(rm x)
hand tree --id `rm x`
hand tree --id "$(rm x)"
hand tree --id <(rm x)
hand tree --id $HOME
hand tree --id {5,--out,x}
hand tree --match *
hand windows # a note'
W=$(rm x); hand tree --id $W
W=$(hand click --id 4 --match Save); hand windows
W=$(hand find --title "$(rm x)"); hand windows
W=$(hand find --title a; rm x); hand windows
PATH=$(hand find --title a); hand windows
PATH=/tmp hand windows
HAND_PACE=quick hand windows
W=$(hand find --title a) rm x
echo '; W=$(hand find --title "' ; rm x ; echo '")'; hand windows
hand windows "
hand
hand windows; (rm x)
for i in 1 2; do hand windows; done
/tmp/hand windows
./hand windows
hands windows
env hand windows
sudo hand windows
rm x
ls
sleep $(rm x)
hand windows\
hand --version
hand tree --id=5
hand tree --id
hand run saved-task
hand screen -- hand windows
hand windows --out x'''.split("\n") + ["", "\n", "hand windows\nrm x", "hand windows # don't\nrm x #'", "hand windows\r\nrm x", "hand tree --match 'a\\\nb'", "2>&1", "hand windows;;rm", "hand windows " + "a" * 5000,
    "hand windows 2>&1rm", "hand windows 2>/dev/nullx", "hand windows 2>/dev/null rm"]
wrong = [("asked about", l) for l in YES if not only_looks(l)] + [("let through", l) for l in NO if only_looks(l)]
for w in wrong: print(*w)
print(len(YES), "looks,", len(NO), "others,", len(wrong), "wrong"); sys.exit(bool(wrong))
