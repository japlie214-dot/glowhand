"""Writes the same small table as spreadsheet files, the way different programs do. book.py FOLDER"""
import sys, zipfile
to = sys.argv[1]
NS = 'xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"

def pack(name, parts, how=zipfile.ZIP_DEFLATED):
    with zipfile.ZipFile(f"{to}/{name}", "w", how) as z:
        for n, t in parts.items(): z.writestr(n, t)

def rels(*all): return '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">' + "".join(f'<Relationship Id="{i}" Type="{REL}/{k}" Target="{t}"/>' for i, k, t in all) + "</Relationships>"

def book(name, sheets, words=(), styles="", first="", how=zipfile.ZIP_DEFLATED, px=""):
    """SHEETS: (name, state, rows as XML). PX is a prefix for every tag, as some programs write one."""
    tag = lambda x: x if not px else x.replace("</", "\0").replace("<", f"<{px}:").replace("\0", f"</{px}:").replace(f"<{px}:?", "<?").replace("xmlns=", f"xmlns:{px}=")
    index = "".join(f'<sheet name="{n}" sheetId="{i}"{state} r:id="rId{i}"/>' for i, (n, state, _) in enumerate(sheets, 1))
    parts = {"[Content_Types].xml": "<Types/>", "_rels/.rels": rels(("a", "officeDocument", "xl/workbook.xml")),
        "xl/workbook.xml": tag(f'<?xml version="1.0"?><workbook {NS}>{first}<sheets>{index}</sheets></workbook>'),
        "xl/_rels/workbook.xml.rels": rels(*[(f"rId{i}", "worksheet", f"worksheets/s{i}.xml") for i in range(1, len(sheets) + 1)], ("w", "sharedStrings", "/xl/words.xml"), ("s", "styles", "styles.xml")),
        "xl/words.xml": tag(f"<sst {NS}>" + "".join(f"<si><t xml:space=\"preserve\">{w}</t></si>" for w in words) + "</sst>"), "xl/styles.xml": tag(f"<styleSheet {NS}>{styles}</styleSheet>")}
    for i, (_, _, rows) in enumerate(sheets, 1): parts[f"xl/worksheets/s{i}.xml"] = tag(f'<worksheet {NS}><cols><col min="1" max="1"/></cols><sheetData>{rows}</sheetData></worksheet>')
    pack(name, parts, how)

STYLES = '<numFmts><numFmt numFmtId="170" formatCode="dd/mm/yyyy;@"/><numFmt numFmtId="171" formatCode="00000"/></numFmts><cellStyleXfs><xf numFmtId="14"/></cellStyleXfs><cellXfs><xf numFmtId="0"/><xf numFmtId="170"/><xf numFmtId="171"/></cellXfs>'
WORDS = ["Name", "Day", "Post code", "In capitals", "Zoë &amp; Söhne", "Bo", "Customers 2026", "Notes"]
S = lambda at, i: f'<c r="{at}" t="s"><v>{i}</v></c>'
people = ('<row r="1">' + S("A1", 6) + '</row><row r="3">' + S("A3", 0) + S("B3", 1) + S("C3", 2) + S("D3", 3) + '</row>'
    '<row r="4">' + S("A4", 4) + '<c r="B4" s="1"><v>46387</v></c><c r="C4" s="2"><v>1234</v></c><c r="D4" t="b"><v>1</v></c></row>'
    '<row r="5"/><row r="6" hidden="1">' + S("A6", 5) + '<c r="B6" s="1"><f>B4+1</f><v>46388</v></c><c r="C6"><v>0.30000000000000004</v></c></row>')
notes = '<row r="1">' + S("A1", 7) + '</row><row r="2">' + S("A2", 6) + '</row>'
# as an office program saves it: shared words, a title above, another sheet before it, one that is hidden
book("office.xlsx", [("Read me", "", notes), ("Old", ' state="hidden"', people.replace("46387", "40000")), ("People", "", people)], WORDS, STYLES)
# as a small library writes it: words in the cells, no places, a prefix, nothing packed
inline = lambda t: f'<c t="inlineStr"><is><t>{t}</t></is></c>'
book("library.xlsx", [("Sheet1", "", "<row>" + inline("Name") + inline("Day") + "</row><row>" + inline("Ann") + '<c s="1"><v>44925</v></c></row>')], (), STYLES, '<workbookPr date1904="1"/>', zipfile.ZIP_STORED, "x")
# formulas that no spreadsheet program has worked out yet, and one that went wrong
book("fresh.xlsx", [("S", "", "<row>" + inline("Name") + inline("Extra") + '</row><row><c><f>"A"&amp;"b"</f></c><c><f>1+1</f></c></row><row>' + inline("Cy") + '<c><f>1+1</f></c></row><row><c t="e"><f>1/0</f><v>#DIV/0!</v></c></row>')], (), STYLES)
book("extra.xlsx", [("S", "", "<row>" + inline("Name") + inline("Extra") + "</row><row>" + inline("Cy") + '<c><f>1+1</f></c></row>')], (), STYLES)

O = 'xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:calcext="urn:org:documentfoundation:names:experimental:calc:xmlns:calcext:1.0"'
t = lambda s: f'<table:table-cell office:value-type="string" calcext:value-type="string"><text:p>{s}</text:p></table:table-cell>'
ods = (f'<?xml version="1.0"?><office:document-content {O}><office:automatic-styles><style:style style:name="ta1" style:family="table"><style:table-properties table:display="true"/></style:style>'
    '<style:style style:name="ta2" style:family="table"><style:table-properties table:display="false"/></style:style></office:automatic-styles><office:body><office:spreadsheet>'
    '<table:table table:name="Old" table:style-name="ta2"><table:table-row>' + t("Name") + '</table:table-row><table:table-row>' + t("Gone") + '</table:table-row></table:table>'
    '<table:table table:name="People" table:style-name="ta1"><table:table-column table:number-columns-repeated="4"/>'
    '<table:table-header-rows><table:table-row>' + t("Name") + t("Day") + t("Post code") + t("In capitals") + '<table:table-cell table:number-columns-repeated="16380"/></table:table-row></table:table-header-rows>'
    '<table:table-row><table:table-cell office:value-type="string"><office:annotation><text:p>ask her first</text:p></office:annotation><text:p>Zoë &amp; <text:span>Söhne</text:span></text:p></table:table-cell>'
    '<table:table-cell office:value-type="date" office:date-value="2026-12-31"><text:p>31/12/26</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="1234"><text:p>01234</text:p></table:table-cell>'
    '<table:table-cell office:value-type="boolean" office:boolean-value="true"><text:p>WAHR</text:p></table:table-cell></table:table-row>'
    '<table:table-row table:visibility="filter"><table:table-cell office:value-type="string"><text:p>Bo</text:p></table:table-cell><table:table-cell table:formula="of:=[.B2]+1" office:value-type="date" office:date-value="2027-01-01"><text:p>01/01/27</text:p></table:table-cell>'
    '<table:table-cell office:value-type="float" office:value="0.3"><text:p>0,3</text:p></table:table-cell></table:table-row>'
    '<table:table-row table:number-rows-repeated="1048573"><table:table-cell table:number-columns-repeated="16384"/></table:table-row></table:table></office:spreadsheet></office:body></office:document-content>')
pack("office.ods", {"mimetype": "application/vnd.oasis.opendocument.spreadsheet", "content.xml": ods, "META-INF/manifest.xml": "<manifest/>"})
pack("locked.ods", {"mimetype": "application/vnd.oasis.opendocument.spreadsheet", "content.xml": "\x01\x02", "META-INF/manifest.xml": "<manifest:encryption-data/>"})
pack("letter.docx", {"[Content_Types].xml": "<Types/>", "word/document.xml": "<document/>"})
open(f"{to}/cut.xlsx", "wb").write(open(f"{to}/office.xlsx", "rb").read()[:700])
open(f"{to}/old.xls", "wb").write(bytes([0xd0, 0xcf, 0x11, 0xe0]) + bytes(600))

# small files that claim to be huge: rows and cells that repeat, spaces that are counted, cells far to the right, one long text in many cells
def one(rows): return f'<?xml version="1.0"?><office:document-content {O}><office:body><office:spreadsheet><table:table table:name="A"><table:table-row>' + t("Name") + f'</table:table-row>{rows}</table:table></office:spreadsheet></office:body></office:document-content>'
wide = '<table:table-cell table:number-columns-repeated="16384" office:value-type="string"><text:p>x</text:p></table:table-cell>'
for name, rows in {"huge-rows.ods": f'<table:table-row table:number-rows-repeated="199000">{wide}</table:table-row>', "huge-spaces.ods": "<table:table-row>" + t('<text:s text:c="1000"/>' * 3000000) + "</table:table-row>",
    "huge-text.ods": f'<table:table-row>{wide.replace(">x<", ">" + "x" * 1000000 + "<")}</table:table-row>'}.items(): pack(name, {"mimetype": "application/vnd.oasis.opendocument.spreadsheet", "content.xml": one(rows)})
head = '<row r="1"><c r="A1" t="s"><v>0</v></c></row>'
book("huge-right.xlsx", [("S", "", head + "".join(f'<row r="{i}"><c r="XFD{i}"><v>1</v></c></row>' for i in range(2, 150000)))], ["Name"])
book("huge-words.xlsx", [("S", "", head + "".join(f'<row r="{i}"><c r="A{i}" t="s"><v>1</v></c></row>' for i in range(2, 20000)))], ["Name", "y" * 1000000])
