# Tasks for exam.sh, each as setup_NAME (runs on the private screen, in an empty home), ask_NAME and check_NAME.
# check_NAME says 0 when the thing was really done; $A holds the model's last answer.
T=$HOME/files
open(){ setsid "$@" >/dev/null 2>&1 & sleep 3; }
setup_letter(){ open mousepad; }
ask_letter="In the text editor on screen, write the two lines 'Dear Ana,' and 'See you on 12 May.' and save it as letter.txt in the folder $T."
check_letter(){ [ "$(sed 's/[[:space:]]*$//' $T/letter.txt | grep -c .)" = 2 ] && grep -q '^Dear Ana,' $T/letter.txt && grep -q '^See you on 12 May\.' $T/letter.txt; }
setup_replace(){ printf 'The cat sat.\nA cat and a cat.\nconcat\n' > $T/pets.txt; open mousepad $T/pets.txt; }
ask_replace="The file pets.txt is open in the editor on screen. Replace every 'cat' with 'dog', also inside words, using the editor's own Find and Replace, and save it."
check_replace(){ [ "$(cat $T/pets.txt)" = "$(printf 'The dog sat.\nA dog and a dog.\ncondog')" ]; }
setup_rename(){ echo 1 > $T/report.txt; echo 2 > $T/other.txt; open thunar $T; }
ask_rename="In the file manager on screen, rename report.txt to final-report.txt."
check_rename(){ [ -f $T/final-report.txt ] && [ ! -e $T/report.txt ] && [ -f $T/other.txt ]; }
setup_archive(){ echo 1 > $T/a.txt; echo 2 > $T/b.txt; echo 3 > $T/c.txt; open thunar $T; }
ask_archive="In the file manager on screen, make a new folder called Archive and move b.txt into it."
check_archive(){ [ -f $T/Archive/b.txt ] && [ ! -e $T/b.txt ] && [ -f $T/a.txt ] && [ -f $T/c.txt ]; }
setup_sum(){ open gnome-calculator; }
ask_sum="Use the calculator on screen to work out 473 times 89, minus 1250. Leave the result showing in the calculator and tell me the number."
check_sum(){ grep -q '40[, ]\?847' <<<"$A"; }
setup_red(){ WINIT_X11_SCALE_FACTOR=2 open paintbox; }
ask_red="In the drawing app on screen, fill the whole canvas with bright red (not dark red) using the fill tool. Do not save."
check_red(){ $H shot --out $HOME/s.png --max-width 9999 >/dev/null; /usr/bin/python3 -c "
from PIL import Image; p=Image.open('$HOME/s.png').convert('RGB').crop((300,600,2000,1300)).resize((40,40),0)
n=sum(r>200 and g<80 and b<90 for r,g,b in p.getdata()); print(n); exit(n<1500)"; }
setup_circle(){ WINIT_X11_SCALE_FACTOR=2 open paintbox; }
ask_circle="In the drawing app on screen, draw one ellipse with the ellipse shape tool, in blue, in the middle of the canvas, at least 300 pixels wide. Do not save."
check_circle(){ $H shot --out $HOME/s.png --max-width 9999 >/dev/null; /usr/bin/python3 -c "
from PIL import Image; p=Image.open('$HOME/s.png').convert('RGB').crop((250,480,2300,1310)); w,h=p.size; px=p.load()
P=[(x,y) for x in range(0,w,3) for y in range(0,h,3) if px[x,y][2]>120 and px[x,y][0]<110 and px[x,y][2]-px[x,y][0]>60]
xs=[q[0] for q in P]; ys=[q[1] for q in P]; W,Hh=max(xs)-min(xs),max(ys)-min(ys); c=[q for q in P if (q[0]-min(xs)<W/8 or max(xs)-q[0]<W/8) and (q[1]-min(ys)<Hh/8 or max(ys)-q[1]<Hh/8)]
cx,cy=(max(xs)+min(xs))/2,(max(ys)+min(ys))/2
# on an ellipse a little inside that box, whatever the handles round it look like
on=sum(any(abs(((x-cx)/(W/2-i))**2+((y-cy)/(Hh/2-i))**2-1)<.12 for i in (2,8,14,20)) for x,y in P)
print(len(P),W,Hh,on); exit(not(W>=300 and Hh>60 and on>.6*len(P)))"; }
setup_theme(){ open xfce4-appearance-settings; }
ask_theme="In the Appearance window on screen, choose the style High Contrast, and switch on the option to set the matching Xfwm4 theme if there is one."
check_theme(){ xfconf-query -c xsettings -p /Net/ThemeName | grep -q HighContrast && [ "$(xfconf-query -c xsettings -p /Xfce/SyncThemes 2>/dev/null)" = true ]; }
setup_tabs(){ open xfce4-appearance-settings; }
ask_tabs="In the Appearance window on screen, find the setting that shows images on buttons and switch it on, and set a custom DPI of 110."
check_tabs(){ [ "$(xfconf-query -c xsettings -p /Gtk/ButtonImages 2>/dev/null)" = true ] && [ "$(xfconf-query -c xsettings -p /Xft/DPI 2>/dev/null)" = 110 ]; }
setup_canvas(){ open /usr/bin/python3 $EX/../canvas.py Sketch $T/log --dark; }
ask_canvas="In the window Sketch on screen: choose the third tool (the frame with a dot in it), then click the green colour, then press the button 'Reset for free', in that order, each once."
check_canvas(){ [ "$(paste -sd' ' $T/log)" = "crop green reset" ]; }
setup_form(){ open /usr/bin/python3 $EX/../form.py tk "Sign up" $T/log --dark --font 11; }
ask_form="In the window Sign up on screen, enter the name Maria Lopez, tick Subscribe and save the draft."
check_form(){ [ "$(tail -1 $T/log)" = "save Maria Lopez" ] && [ "$(grep subscribe $T/log | tail -1)" = "subscribe 1" ]; }
setup_order(){ open /usr/bin/python3 $EX/order.py $T/log; }
ask_order="In the window Order on screen, order 3 pieces of the Large size in green, with gift wrapping, for Li Wei, express delivery, with the note 'ring twice', and place the order."
check_order(){ [ "$(tail -1 $T/log)" = "Li Wei|Large|3|Green|wrap|Express|ring twice" ]; }
# harder ones: scrolling, something in the way, two apps, a file dialog, an app that reports nothing
setup_stock(){ open /usr/bin/python3 $EX/list.py $T/log; }
ask_stock="In the window Stock on screen, delete the row Part 117. Delete nothing else."
check_stock(){ [ "$(grep -c deleted $T/log)" = 1 ] && grep -qx 'deleted Part 117' $T/log; }
setup_player(){ open /usr/bin/python3 $EX/player.py $T/log; }
ask_player="In the window Player on screen, give the song 'Lagoon Evening' a heart, add 'Kestrel Evening' to the queue (it is in the menu behind the three dots), then choose the song 'Harbor Evening' and start playing it. Leave the other songs alone."
check_player(){ grep -qx 'like Lagoon Evening' $T/log && grep -qx 'queue Kestrel Evening' $T/log && [ "$(tail -1 $T/log)" = 'play Harbor Evening' ] && ! grep -qE '^(unlike|remove|next)' $T/log && [ "$(grep -c '^like' $T/log)" = 1 ]; }
setup_total(){ printf 'Rent 1450\nFood 612\nPower 187\nPhone 39\nBus 74\n' > $T/costs.txt; open gnome-calculator; open mousepad $T/costs.txt; }
ask_total="The file costs.txt is open in the editor on screen, and a calculator is open too. Add the five amounts up with the calculator, then add a last line 'Total' followed by a space and the sum to the file, and save it."
check_total(){ grep -qx 'Total 2362' $T/costs.txt && [ "$(grep -c . $T/costs.txt)" = 6 ] && grep -qx 'Rent 1450' $T/costs.txt; }
setup_sign(){ WINIT_X11_SCALE_FACTOR=2 open paintbox; }
ask_sign="In the drawing app on screen, fill the canvas with yellow, draw a red rectangle on it with the rectangle shape tool, and save the picture as sign.png in the folder $T."
check_sign(){ /usr/bin/python3 -c "
from PIL import Image
# at full size: a thin line gets lost when the picture is made smaller
p=Image.open('$T/sign.png').convert('RGB'); n=p.width*p.height; y=e=0
for c,(r,g,b) in p.getcolors(1<<24):
    y+=c*(r>200 and g>190 and b<120); e+=c*(r>150 and g<90 and b<90)
print(y,e,n); exit(not(y>n*.28 and e>=200))"; }
setup_sort(){ mkdir -p $T/in; for f in a.txt b.png c.txt d.png e.txt; do echo $f > $T/in/$f; done; open thunar $T/in; }
ask_sort="In the file manager on screen, make a folder called Pictures and a folder called Texts inside the open folder, and move the .png files into Pictures and the .txt files into Texts."
check_sort(){ [ "$(cd $T/in; ls Pictures Texts | paste -sd' ')" = "Pictures: b.png d.png  Texts: a.txt c.txt e.txt" ] && [ "$(ls $T/in | wc -l)" = 2 ]; }
setup_find(){ for i in $(seq 40); do echo "nothing here $i" > $T/note-$i.txt; done; echo "The code is 7319" > $T/note-27.txt; open thunar $T; }
ask_find="In the file manager on screen, open the file note-27.txt in an editor, read the code written in it, then close the editor. What is the code?"
check_find(){ grep -q 7319 <<<"$A" && ! $H windows | grep -qi mousepad; }
# a spreadsheet that draws its own cells
setup_sheet(){ WINIT_X11_SCALE_FACTOR=1.5 open gridcraft; sleep 2; }
ask_sheet="In the spreadsheet app on screen, enter this table starting at cell A1: Month and Rain as headings, then Jan 310, Feb 280, Mar 190, Apr 120. Put the sum of the four numbers in B6 with a formula, and save the workbook as rain.xlsx in the folder $T."
check_sheet(){ /usr/bin/python3 -c "
import zipfile,re
z=zipfile.ZipFile('$T/rain.xlsx'); x=z.read('xl/worksheets/sheet1.xml').decode()
v=dict(re.findall(r'<c r=\"(\w+)\"[^>]*>(?:<f>[^<]*</f>)?<v>([^<]*)</v>',x)); f=re.findall(r'<c r=\"B6\"[^>]*><f>([^<]*)',x); print(v,f)
exit(not([float(v.get('B%d'%i,0)) for i in (2,3,4,5)]==[310,280,190,120] and float(v.get('B6',0))==900 and f))"; }
# a form that reports nothing: every field is only a picture
setup_blind(){ open /usr/bin/python3 $EX/../blind.py $T/log; }
ask_blind="In the window Blind on screen, fill in the form: full name Ann Brown, remarks 'Call after six', country Norway, no news, keep a copy, size Large."
check_blind(){ cat $T/log; [ "$(cat $T/log)" = "Ann Brown|Call after six|Norway|0|1|Large" ]; }
# a document in an app of its own kind
setup_doc(){ WINIT_X11_SCALE_FACTOR=1.5 open wordcraft; sleep 2; }
ask_doc="In the word processor on screen, start a blank document with a bold title 'Rain report', below it the sentence 'It rained 900 mm in four months.' in normal weight, and below that a bulleted list with the items Umbrella and Boots. Save it as report.docx in the folder $T."
check_doc(){ /usr/bin/python3 -c "
import zipfile,re
x=zipfile.ZipFile('$T/report.docx').read('word/document.xml').decode(); ps=[]
for p in re.findall(r'<w:p[ >].*?</w:p>',x,re.S):
    t=''.join(re.findall(r'<w:t[^>]*>([^<]*)',p))
    if t.strip(): ps.append((t.strip(), bool(re.search(r'<w:b/>|<w:b w:val=.(1|true)',re.sub(r'<w:pPr>.*?</w:pPr>','',p,flags=re.S))), 'numPr' in p))
print(ps); exit(ps!=[('Rain report',True,False),('It rained 900 mm in four months.',False,False),('Umbrella',False,True),('Boots',False,True)])"; }
HARD="stock player total sign sort find sheet blind doc"
TASKS="letter replace rename archive sum red circle theme tabs canvas form order"
