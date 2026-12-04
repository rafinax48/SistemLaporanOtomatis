import os
import sys
import json
import base64
import re
import uuid
import subprocess
from datetime import datetime
from docx import Document
from docx.shared import Pt, Inches, Cm
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_BREAK
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.oxml.ns import qn
from docx.oxml import OxmlElement
from PIL import Image as PILImage
from dotenv import load_dotenv

# Base directory
BASE_DIR = os.path.dirname(os.path.abspath(__file__))

# Load config
load_dotenv(os.path.join(BASE_DIR, ".env"))
load_dotenv(r"C:\Users\HERITAGE\Documents\Kuliah\Semester 5\Sistem Laporan\.env.local")

API_KEY = os.getenv("NINEROUTER_API_KEY", "sk-e318a1c54061784e-5vo9dy-c115e232")
BASE_URL = os.getenv("NINEROUTER_BASE_URL", "http://127.0.0.1:20128/v1")
MODEL_ID = os.getenv("NINEROUTER_MODEL_ID", "gemini/gemini-3.5-flash-lite")

TEMPLATE_PATH = os.getenv("LAPRAK_TEMPLATE_PATH") or os.path.join(BASE_DIR, "Laporan SA 1.docx")
OUTPUT_DIR = os.getenv("LAPRAK_OUTPUT_DIR") or os.path.join(BASE_DIR, "public", "outputs")
UPLOAD_DIR = os.getenv("LAPRAK_UPLOAD_DIR") or os.path.join(BASE_DIR, "public", "uploads")

os.makedirs(OUTPUT_DIR, exist_ok=True)
os.makedirs(UPLOAD_DIR, exist_ok=True)

def save_base64_image(image_data, prefix="img"):
    """Saves base64 or data URL image to the uploads folder and returns its path."""
    if not image_data or not isinstance(image_data, str):
        return None
    
    if os.path.exists(image_data):
        return image_data
    relative_path = os.path.join(BASE_DIR, image_data.lstrip("/\\"))
    if os.path.exists(relative_path):
        return relative_path

    ext = "png"
    if "data:image/" in image_data:
        match = re.search(r"data:image/(\w+);base64,(.+)", image_data)
        if match:
            ext = match.group(1).lower()
            if ext == "jpeg": ext = "jpg"
            image_data = match.group(2)
        else:
            image_data = image_data.split(",")[-1]
    
    try:
        raw_bytes = base64.b64decode(image_data)
        filename = f"{prefix}_{uuid.uuid4().hex[:8]}.{ext}"
        filepath = os.path.join(UPLOAD_DIR, filename)
        with open(filepath, "wb") as f:
            f.write(raw_bytes)
        return filepath
    except Exception as e:
        print(f"Warning: Failed to decode base64 image: {e}", file=sys.stderr)
        return None

def normalize_images(input_data, list_key, single_key, prefix="img"):
    """
    Accepts either a list of image items:
      [{'order': 1, 'image': '...', 'caption': '...', 'url': '...'}, ...]
    or a single image string, or a JSON string.
    Returns a sorted list of dicts:
      [{'order': 1, 'path': '/path/to/img', 'caption': '...'}, ...]
    """
    raw_val = input_data.get(list_key) or input_data.get(single_key)
    if not raw_val:
        return []
    
    if isinstance(raw_val, str):
        raw_val = raw_val.strip()
        if raw_val.startswith("[") and raw_val.endswith("]"):
            try:
                raw_val = json.loads(raw_val)
            except Exception:
                pass

    items = []
    if isinstance(raw_val, list):
        for idx, item in enumerate(raw_val):
            if isinstance(item, dict):
                img_data = item.get("image") or item.get("url") or item.get("path")
                if img_data:
                    saved_path = save_base64_image(img_data, f"{prefix}_{idx+1}")
                    if saved_path:
                        items.append({
                            "order": int(item.get("order", idx + 1)),
                            "path": saved_path,
                            "caption": item.get("caption", "").strip(),
                            "explanation": item.get("explanation", "").strip()
                        })
            elif isinstance(item, str) and item.strip():
                saved_path = save_base64_image(item, f"{prefix}_{idx+1}")
                if saved_path:
                    items.append({
                        "order": idx + 1,
                        "path": saved_path,
                        "caption": "",
                        "explanation": ""
                    })
    elif isinstance(raw_val, str) and raw_val.strip():
        saved_path = save_base64_image(raw_val, prefix)
        if saved_path:
            items.append({
                "order": 1,
                "path": saved_path,
                "caption": "",
                "explanation": ""
            })

    items.sort(key=lambda x: int(x.get("order", 999)))
    return items

def normalize_codes(input_data, list_key, single_key, default_title="Program Utama"):
    """
    Accepts list of code items:
      [{'order': 1, 'title': '...', 'code': '...'}, ...]
    or single string, or JSON string.
    Returns a sorted list of dicts:
      [{'order': 1, 'title': '...', 'code': '...'}, ...]
    """
    raw_val = input_data.get(list_key) or input_data.get(single_key)
    if not raw_val:
        return []

    if isinstance(raw_val, str):
        raw_val = raw_val.strip()
        if raw_val.startswith("[") and raw_val.endswith("]"):
            try:
                raw_val = json.loads(raw_val)
            except Exception:
                pass

    items = []
    if isinstance(raw_val, list):
        for idx, item in enumerate(raw_val):
            if isinstance(item, dict):
                c = item.get("code") or ""
                if c.strip():
                    items.append({
                        "order": int(item.get("order", idx + 1)),
                        "title": item.get("title", f"Program {idx+1}").strip() or f"Program {idx+1}",
                        "code": c
                    })
            elif isinstance(item, str) and item.strip():
                items.append({
                    "order": idx + 1,
                    "title": f"Program {idx+1}",
                    "code": item
                })
    elif isinstance(raw_val, str) and raw_val.strip():
        items.append({
            "order": 1,
            "title": default_title,
            "code": raw_val
        })

    items.sort(key=lambda x: int(x.get("order", 999)))
    return items

def format_font(run, size=11, name="Calibri", bold=False, italic=False, caps=False):
    """Formats a run with Calibri font, 11pt default, and specified styling."""
    run.font.size = Pt(size)
    run.font.name = name
    run._element.rPr.rFonts.set(qn('w:ascii'), name)
    run._element.rPr.rFonts.set(qn('w:hAnsi'), name)
    run._element.rPr.rFonts.set(qn('w:eastAsia'), name)
    run._element.rPr.rFonts.set(qn('w:cs'), name)
    run.bold = bold
    run.italic = italic
    if caps:
        run.font.all_caps = True

def apply_a4_and_margins(doc):
    """
    Strictly forces all sections to A4 standard (21.0 cm x 29.7 cm)
    and uniform 3.0 cm margins on all four sides (Top, Bottom, Left, Right).
    """
    for sec in doc.sections:
        sec.page_width = Cm(21.0)
        sec.page_height = Cm(29.7)
        sec.top_margin = Cm(3.0)
        sec.bottom_margin = Cm(3.0)
        sec.left_margin = Cm(3.0)
        sec.right_margin = Cm(3.0)

def format_and_center_cover(doc):
    """
    Fixes cover alignment and logo centering.
    Removes legacy XML right-indent (<w:ind w:right='...'>) that pushed cover text to the right,
    resets left/right indents to 0, sets paragraph alignment to CENTER,
    and updates logo drawing positionH to <wp:align>center</wp:align>.
    """
    for idx in range(min(27, len(doc.paragraphs))):
        p = doc.paragraphs[idx]
        for elem in p._element.iter():
            if elem.tag.endswith('positionH'):
                for child in list(elem):
                    elem.remove(child)
                align_elem = OxmlElement('wp:align')
                align_elem.text = 'center'
                elem.append(align_elem)
        if p._element.pPr is not None:
            ind = p._element.pPr.find(qn('w:ind'))
            if ind is not None:
                p._element.pPr.remove(ind)
        p.paragraph_format.left_indent = Cm(0)
        p.paragraph_format.right_indent = Cm(0)
        p.paragraph_format.first_line_indent = Cm(0)
        p.alignment = WD_ALIGN_PARAGRAPH.CENTER

def add_clean_justified_paragraphs(doc, text, space_before=Pt(2), space_after=Pt(5), line_spacing=1.15, font_size=11, font_name="Calibri", left_indent=None, first_line_indent=None):
    """
    Splits text by newlines into individual true paragraphs (<w:p>) to prevent Word's
    soft-break justification bug (where lines ending with a manual break get words
    stretched awkwardly across the margin).
    """
    if not text:
        return []
    raw_paras = [p.strip() for p in re.split(r'\r?\n', str(text)) if p.strip()]
    created = []
    for p_txt in raw_paras:
        clean_txt = re.sub(r'[ \t]+', ' ', p_txt)
        p = doc.add_paragraph()
        p.alignment = WD_ALIGN_PARAGRAPH.JUSTIFY
        p.paragraph_format.space_before = space_before
        p.paragraph_format.space_after = space_after
        p.paragraph_format.line_spacing = line_spacing
        if left_indent is not None:
            p.paragraph_format.left_indent = left_indent
        if first_line_indent is not None:
            p.paragraph_format.first_line_indent = first_line_indent
        r = p.add_run(clean_txt)
        format_font(r, size=font_size, name=font_name)
        created.append(p)
    return created

def parse_bahan_list(raw_bahan, default_tools=None):
    """
    Intelligently parses tools/materials.
    Avoids chopping items with internal commas or trailing connectors
    (e.g. 'Pustaka/Modul: Item 1, Item 2, dan Item 3') into broken sub-bullets.
    """
    if not raw_bahan:
        return default_tools or []
        
    if isinstance(raw_bahan, str):
        s = raw_bahan.strip()
        if s.startswith("[") and s.endswith("]"):
            try:
                raw_bahan = json.loads(s)
            except Exception:
                pass

    raw_items = []
    if isinstance(raw_bahan, list):
        raw_items = [str(b).strip() for b in raw_bahan if str(b).strip()]
    else:
        raw_str = str(raw_bahan).strip()
        if "\n" in raw_str:
            raw_items = [line.strip() for line in raw_str.split("\n") if line.strip()]
        else:
            raw_items = [b.strip() for b in raw_str.split(",") if b.strip()]

    merged = []
    for item in raw_items:
        clean_item = re.sub(r'^(?:[0-9]+[\.\)]\s*|[a-zA-Z][\.\)]\s*|[•\-\*]\s*)', '', item).strip()
        clean_item = clean_item.strip('"\'')
        if not clean_item:
            continue
        
        lower_item = clean_item.lower()
        is_continuation = False
        if lower_item.startswith(('dan ', 'serta ', 'and ', '& ')):
            is_continuation = True
        elif merged and (':' not in clean_item) and (':' in merged[-1]):
            is_continuation = True

        if is_continuation and merged:
            merged[-1] = f"{merged[-1]}, {clean_item}"
        else:
            merged.append(clean_item)
            
    return merged if merged else (default_tools or [])

def insert_image_proportional(paragraph, image_path, max_w_in=5.5, max_h_in=5.5):
    """
    Inserts image into paragraph with proportional dimensions,
    ensuring it does NOT exceed max_w_in and max_h_in on A4 page.
    """
    if not image_path or not os.path.exists(image_path):
        return None
    paragraph.alignment = WD_ALIGN_PARAGRAPH.CENTER
    paragraph.paragraph_format.space_before = Pt(3)
    paragraph.paragraph_format.space_after = Pt(3)

    w_in = max_w_in
    h_in = max_h_in
    try:
        with PILImage.open(image_path) as im:
            px_w, px_h = im.size
        aspect = px_h / px_w if px_w > 0 else 1.0
        if (max_w_in * aspect) > max_h_in:
            h_in = max_h_in
            w_in = max_h_in / aspect
        else:
            w_in = max_w_in
            h_in = max_w_in * aspect
    except Exception as e:
        print(f"Warning: PIL failed reading image dimensions: {e}", file=sys.stderr)
        w_in = max_w_in
        h_in = None

    run = paragraph.add_run()
    if h_in:
        run.add_picture(image_path, width=Inches(w_in), height=Inches(h_in))
    else:
        run.add_picture(image_path, width=Inches(w_in))
    return paragraph

def set_table_width_exact_cm(table, width_cm=14.0, left_indent_cm=0.5):
    """
    Strictly forces table width to width_cm (default 14.0 cm on A4)
    with left indent left_indent_cm (0.5 cm) matching the level hierarchy.
    """
    width_dxa = int((width_cm / 2.54) * 1440)
    table.autofit = False
    table.alignment = WD_TABLE_ALIGNMENT.LEFT
    tblPr = table._tbl.tblPr
    tblW = tblPr.find(qn('w:tblW'))
    if tblW is None:
        tblW = OxmlElement('w:tblW')
        tblPr.append(tblW)
    tblW.set(qn('w:type'), 'dxa')
    tblW.set(qn('w:w'), str(width_dxa))

    if left_indent_cm is not None:
        indent_dxa = int((left_indent_cm / 2.54) * 1440)
        tblInd = tblPr.find(qn('w:tblInd'))
        if tblInd is None:
            tblInd = OxmlElement('w:tblInd')
            tblPr.append(tblInd)
        tblInd.set(qn('w:type'), 'dxa')
        tblInd.set(qn('w:w'), str(indent_dxa))

    for row in table.rows:
        trPr = row._tr.get_or_add_trPr()
        trPr.append(OxmlElement('w:cantSplit'))
        for cell in row.cells:
            cell.width = Inches(width_cm / 2.54)
            tcPr = cell._tc.get_or_add_tcPr()
            tcW = tcPr.find(qn('w:tcW'))
            if tcW is None:
                tcW = OxmlElement('w:tcW')
                tcPr.append(tcW)
            tcW.set(qn('w:type'), 'dxa')
            tcW.set(qn('w:w'), str(width_dxa))

def create_code_table(doc, code_text, title=None, width_cm=14.0, left_indent_cm=0.5):
    """
    Creates a code block table with line numbers on the left (2 columns),
    outer box border (Table Grid with no inside borders), Courier New font,
    exact width (14.0 cm), and optional centered title (e.g. 'Kode Program 2.1 ...').
    """
    if title:
        p_title = doc.add_paragraph()
        p_title.alignment = WD_ALIGN_PARAGRAPH.CENTER
        p_title.paragraph_format.space_before = Pt(8)
        p_title.paragraph_format.space_after = Pt(3)
        p_title.paragraph_format.keep_with_next = True
        r_title = p_title.add_run(title)
        format_font(r_title, size=11, name="Calibri", bold=True)

    lines = str(code_text or "").splitlines()
    if not lines:
        lines = [""]

    table = doc.add_table(rows=len(lines), cols=2)
    table.style = 'Table Grid'
    table.alignment = WD_TABLE_ALIGNMENT.CENTER

    # Outer box border only (top, left, bottom, right), no insideH or insideV
    tblPr = table._tbl.tblPr
    tblBorders = OxmlElement('w:tblBorders')
    for b_name in ['top', 'left', 'bottom', 'right']:
        b = OxmlElement(f'w:{b_name}')
        b.set(qn('w:val'), 'single')
        b.set(qn('w:sz'), '4')
        b.set(qn('w:space'), '0')
        b.set(qn('w:color'), '000000')
        tblBorders.append(b)
    for b_name in ['insideH', 'insideV']:
        b = OxmlElement(f'w:{b_name}')
        b.set(qn('w:val'), 'none')
        tblBorders.append(b)
    tblPr.append(tblBorders)

    col0_w_dxa = int((0.85 / 2.54) * 1440)
    col1_w_dxa = int(((width_cm - 0.85) / 2.54) * 1440)
    total_dxa = col0_w_dxa + col1_w_dxa

    tblW = OxmlElement('w:tblW')
    tblW.set(qn('w:type'), 'dxa')
    tblW.set(qn('w:w'), str(total_dxa))
    tblPr.append(tblW)

    if left_indent_cm is not None:
        indent_dxa = int((left_indent_cm / 2.54) * 1440)
        tblInd = OxmlElement('w:tblInd')
        tblInd.set(qn('w:type'), 'dxa')
        tblInd.set(qn('w:w'), str(indent_dxa))
        tblPr.append(tblInd)

    for idx, line_text in enumerate(lines, 1):
        row = table.rows[idx - 1]
        trPr = row._tr.get_or_add_trPr()
        trPr.append(OxmlElement('w:cantSplit'))
        
        # Col 0: Line number
        c0 = row.cells[0]
        c0.width = Inches(0.85 / 2.54)
        tcPr0 = c0._tc.get_or_add_tcPr()
        tcW0 = OxmlElement('w:tcW')
        tcW0.set(qn('w:type'), 'dxa')
        tcW0.set(qn('w:w'), str(col0_w_dxa))
        tcPr0.append(tcW0)
        
        p0 = c0.paragraphs[0]
        p0.alignment = WD_ALIGN_PARAGRAPH.LEFT
        p0.paragraph_format.space_before = Pt(0.5)
        p0.paragraph_format.space_after = Pt(0.5)
        p0.paragraph_format.line_spacing = 1.0
        r0 = p0.add_run(str(idx))
        format_font(r0, size=9.5, name="Courier New")
        
        # Col 1: Code line
        c1 = row.cells[1]
        c1.width = Inches((width_cm - 0.85) / 2.54)
        tcPr1 = c1._tc.get_or_add_tcPr()
        tcW1 = OxmlElement('w:tcW')
        tcW1.set(qn('w:type'), 'dxa')
        tcW1.set(qn('w:w'), str(col1_w_dxa))
        tcPr1.append(tcW1)
        
        p1 = c1.paragraphs[0]
        p1.alignment = WD_ALIGN_PARAGRAPH.LEFT
        p1.paragraph_format.space_before = Pt(0.5)
        p1.paragraph_format.space_after = Pt(0.5)
        p1.paragraph_format.line_spacing = 1.0
        r1 = p1.add_run(line_text if line_text else " ")
        format_font(r1, size=9.5, name="Courier New")

    return table

def clean_question_text(q_item):
    """
    Cleans any existing numbering/bullet prefixes from question string
    (e.g., '1. A. ', 'A. ', '1) ', '• ') so re-indexing does not duplicate prefixes.
    """
    cleaned = str(q_item).strip()
    while True:
        prev = cleaned
        cleaned = re.sub(r'^(?:[0-9]+[\.\)]\s*|[a-zA-Z][\.\)]\s*|[•\-\*]\s*)', '', cleaned).strip()
        if cleaned == prev:
            break
    return cleaned

def clean_step_line(line):
    """
    Ensures points use '-' strictly.
    Strips leading '1. ', '1) ', '• ', '* ', '- ', quotes, etc.
    """
    line = str(line).strip().strip('"\'')
    if not line:
        return ""
    while True:
        prev = line
        line = re.sub(r'^(?:\d+[\.\)]\s*|[a-zA-Z][\.\)]\s*|[•\-\*]\s*)', '', line).strip()
        line = line.strip('"\'').strip()
        if line == prev:
            break
    return f"- {line}" if line else ""

def clean_caption_text(cap):
    """
    Strips unwanted '#1', '#2', 'Gambar X.Y:', 'Kode Program X.Y:', and normalizes whitespace.
    """
    if not cap:
        return ""
    c = str(cap).strip()
    c = re.sub(r'#\s*\d+', '', c).strip()
    c = re.sub(r'^(?:Gambar|Tabel|Kode Program|Tabel Kode)\s*\d+[\.\d]*\s*[:.-]?\s*', '', c, flags=re.IGNORECASE).strip()
    c = re.sub(r'^\s*[:.-]\s*', '', c).strip()
    c = re.sub(r'\s{2,}', ' ', c).strip()
    return c

def convert_docx_to_pdf(docx_path, pdf_path):
    """Converts a DOCX file to PDF using Windows Word COM Automation."""
    abs_docx = os.path.abspath(docx_path).replace("'", "''")
    abs_pdf = os.path.abspath(pdf_path).replace("'", "''")
    
    ps_cmd = (
        f"$word = New-Object -ComObject Word.Application; "
        f"$word.Visible = $false; "
        f"$word.DisplayAlerts = 0; "
        f"$word.ScreenUpdating = $false; "
        f"try {{ "
        f"  $doc = $word.Documents.Open('{abs_docx}', $false, $true); "
        f"  $doc.SaveAs([ref]'{abs_pdf}', [ref]17); "
        f"  $doc.Close([ref]$false); "
        f"}} finally {{ "
        f"  $word.Quit(); "
        f"}}"
    )
    
    try:
        proc = subprocess.run(
            ["powershell", "-NoProfile", "-NonInteractive", "-Command", ps_cmd],
            capture_output=True,
            text=True,
            timeout=50
        )
        return os.path.exists(pdf_path)
    except Exception as e:
        print(f"Warning converting PDF via Word COM: {e}", file=sys.stderr)
        return False

def format_cover_jadwal(tanggal, tempat):
    clean_tgl = str(tanggal or "").strip()
    clean_tmp = str(tempat or "").strip()
    
    if not clean_tgl and not clean_tmp:
        return ""
    if not clean_tmp:
        return clean_tgl
    if not clean_tgl:
        return clean_tmp

    tmp_has_time = bool(re.search(r'\d{1,2}[:.]\d{2}', clean_tmp))
    tgl_has_time = bool(re.search(r'\d{1,2}[:.]\d{2}', clean_tgl))

    # Jika 'tempat' (jadwal) sudah memiliki jam dan 'tanggal' juga memuat jam,
    # bersihkan jam dari tanggal agar tidak terjadi duplikasi ganda
    if tmp_has_time and tgl_has_time:
        clean_tgl = re.sub(r'\b\d{1,2}[:.]\d{2}\s*(?:-|–|—|s/d|/)?\s*\d{1,2}[:.]\d{2}\b', '', clean_tgl)
        clean_tgl = re.sub(r'\b\d{1,2}[:.]\d{2}\b', '', clean_tgl)
        clean_tgl = re.sub(r'\s{2,}', ' ', clean_tgl).strip(' ,/–-')

    # Bersihkan nama hari berulang jika tempat diawali nama hari yang sama
    days = ["senin", "selasa", "rabu", "kamis", "jumat", "jum'at", "sabtu", "minggu"]
    for day in days:
        if day in clean_tgl.lower() and clean_tmp.lower().startswith(day):
            clean_tmp = clean_tmp[len(day):].lstrip(' ,:-/')
            break

    if clean_tmp.lower() in clean_tgl.lower():
        return clean_tgl
    if clean_tgl.lower() in clean_tmp.lower():
        return clean_tmp
        
    return f"{clean_tgl} / {clean_tmp}" if clean_tmp else clean_tgl

def get_dynamic_default_tools(nama_laporan, materi=""):
    comb = f"{nama_laporan} {materi}".lower()
    if any(k in comb for k in ["multimedia", "audio", "video", "animasi", "blender", "maya"]):
        return [
            "Perangkat Keras PC / Laptop",
            "Sistem Operasi Komputer (Windows / Linux)",
            "Software Pengolah Audio-Visual & Rendering 2D/3D (Adobe Premiere / Audacity / Maya / Blender)",
            "Web Browser Google Chrome & Pemutar Media"
        ]
    if any(k in comb for k in ["bahasa", "nlp", "token", "sastrawi", "nltk"]):
        return [
            "Perangkat Keras PC / Laptop",
            "Sistem Operasi Komputer",
            "Interpreter Python 3.10+ (Lingkungan NLP & Data Science)",
            "Visual Studio Code / Jupyter Notebook",
            "Pustaka & Modul: NLTK, PySastrawi, Regex, Scikit-Learn"
        ]
    if any(k in comb for k in ["mendalam", "deep", "neural", "cnn", "lstm"]):
        return [
            "Perangkat Keras PC / Laptop (Akselerasi GPU CUDA)",
            "Interpreter Python 3.10+",
            "Google Colab / Jupyter Lab / Visual Studio Code",
            "Pustaka & Modul: PyTorch, TensorFlow, Keras, NumPy, Matplotlib"
        ]
    if any(k in comb for k in ["web", "php", "laravel", "express"]):
        return [
            "Perangkat Keras PC / Laptop",
            "Sistem Operasi Komputer",
            "Web Server Apache / Nginx & Node.js Runtime (XAMPP Control Panel)",
            "Visual Studio Code",
            "RDBMS MySQL / MariaDB Server & Postman API Client"
        ]
    if any(k in comb for k in ["keamanan", "security", "kripto"]):
        return [
            "Perangkat Keras PC / Laptop",
            "Sistem Operasi Komputer (Linux / Windows)",
            "Interpreter Python 3.x",
            "Terminal Konsol Linux / Windows",
            "Perangkat Analisis Keamanan & Kriptografi (Pustaka hashlib, Wireshark)"
        ]
    if any(k in comb for k in ["basis data", "database", "sql"]):
        return [
            "Perangkat Keras PC / Laptop",
            "Sistem Operasi Komputer",
            "RDBMS MySQL / MariaDB Server 8.0+",
            "phpMyAdmin / DBeaver / Terminal SQL",
            "Modul Praktikum Basis Data FTI UAD"
        ]
    if any(k in comb for k in ["jaringan", "network", "cisco"]):
        return [
            "Perangkat Keras PC / Laptop",
            "Sistem Operasi Komputer",
            "Cisco Packet Tracer / Wireshark Protocol Analyzer",
            "Terminal Jaringan"
        ]
    return [
        "Perangkat Keras PC / Laptop",
        "Compiler C++ (MinGW GCC / Clang / Dev-C++)",
        "Visual Studio Code / Dev-C++",
        "Library standar <iostream>"
    ]

def generate_report(user_input):
    if not os.path.exists(TEMPLATE_PATH):
        raise FileNotFoundError(f"Template Word tidak ditemukan pada: {TEMPLATE_PATH}")

    doc = Document(TEMPLATE_PATH)
    
    # 0. Enforce A4 standard (21.0cm x 29.7cm) and uniform 3.0cm margins on all 4 sides
    apply_a4_and_margins(doc)

    # 1. Format and perfectly center cover text & logo (clears legacy indent and centers anchor)
    format_and_center_cover(doc)

    # 2. Identitas Laporan & Mahasiswa
    nama_laporan = user_input.get('nama_laporan') or user_input.get('namaLaporan') or "Praktikum Strategi Algoritma"
    materi = user_input.get('materi') or "Laporan Praktikum"
    tanggal = user_input.get('tanggal') or datetime.now().strftime("%A %d %B %Y")
    tempat = user_input.get('tempat') or "Laboratorium Komputer"
    
    nama_mahasiswa = user_input.get('nama_mahasiswa') or user_input.get('nama') or "Rafi Satya Prayoga"
    nim = user_input.get('nim') or "2400018208"

    # Normalized ordered images & codes
    pretest_images = normalize_images(user_input, 'images_pretest', 'img_pretest', 'pretest')
    laprak_codes = normalize_codes(user_input, 'codes_laprak', 'kode_program', 'Program Utama')
    laprak_images = normalize_images(user_input, 'images_laprak', 'img_laprak', 'laprak')
    posttest_codes = normalize_codes(user_input, 'codes_posttest', 'kode_posttest', 'Program Posttest')
    posttest_images = normalize_images(user_input, 'images_posttest', 'img_posttest', 'posttest')

    # =========================================================================
    # A. COVER - Font Calibri, Ukuran 11 pt, Simetris & Terpusat Sempurna
    # =========================================================================
    # Paragraph 2: LAPORAN PRAKTIKUM
    if len(doc.paragraphs) > 2:
        doc.paragraphs[2].text = ""
        run2 = doc.paragraphs[2].add_run("LAPORAN PRAKTIKUM")
        format_font(run2, size=11, name="Calibri", bold=True)
        doc.paragraphs[2].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 3: Nama Praktikum (Huruf Kapital Penuh)
    if len(doc.paragraphs) > 3:
        doc.paragraphs[3].text = ""
        run3 = doc.paragraphs[3].add_run(nama_laporan.upper())
        format_font(run3, size=11, name="Calibri", bold=True)
        doc.paragraphs[3].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 4: Materi (Format MATERI \n [JUDUL MATERI])
    if len(doc.paragraphs) > 4:
        doc.paragraphs[4].text = ""
        clean_materi = re.sub(r'^(?:praktikum\s*\d+\s*:\s*|minggu\s*\d+\s*:\s*)+', '', materi, flags=re.IGNORECASE).strip()
        run4_label = doc.paragraphs[4].add_run("MATERI\n")
        format_font(run4_label, size=11, name="Calibri", bold=True)
        run4_val = doc.paragraphs[4].add_run(clean_materi.upper())
        format_font(run4_val, size=11, name="Calibri", bold=True)
        doc.paragraphs[4].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 5: Jadwal / Tempat (Pencegahan Teks Duplikat & Format Slot Jam)
    if len(doc.paragraphs) > 5:
        doc.paragraphs[5].text = ""
        cover_jadwal = format_cover_jadwal(tanggal, tempat)
        run5 = doc.paragraphs[5].add_run(cover_jadwal.upper())
        format_font(run5, size=11, name="Calibri", bold=True)
        doc.paragraphs[5].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 14: Disusun Oleh: (Calibri 11 Bold Center)
    if len(doc.paragraphs) > 14:
        doc.paragraphs[14].text = ""
        run14 = doc.paragraphs[14].add_run("Disusun Oleh:")
        format_font(run14, size=11, name="Calibri", bold=True)
        doc.paragraphs[14].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 15: Nama Mahasiswa (TIDAK BOLD, Calibri 11 Center)
    if len(doc.paragraphs) > 15:
        doc.paragraphs[15].text = ""
        run_nama = doc.paragraphs[15].add_run(nama_mahasiswa)
        format_font(run_nama, size=11, name="Calibri", bold=False)
        doc.paragraphs[15].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 16: NIM Mahasiswa Saja Tanpa Kelas (TIDAK BOLD, Calibri 11 Center)
    if len(doc.paragraphs) > 16:
        doc.paragraphs[16].text = ""
        nim_clean = str(nim).strip()
        run_nim = doc.paragraphs[16].add_run(nim_clean)
        format_font(run_nim, size=11, name="Calibri", bold=False)
        doc.paragraphs[16].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # Paragraph 21..25: Institusi UAD (Calibri 11 Bold Center)
    institusi_map = {
        21: "PROGRAM STUDI S1 INFORMATIKA",
        22: "FAKULTAS TEKNOLOGI INDUSTRI",
        23: "UNIVERSITAS AHMAD DAHLAN",
        25: "2026"
    }
    for idx_p, txt in institusi_map.items():
        if len(doc.paragraphs) > idx_p:
            doc.paragraphs[idx_p].text = ""
            r = doc.paragraphs[idx_p].add_run(txt)
            format_font(r, size=11, name="Calibri", bold=True)
            doc.paragraphs[idx_p].alignment = WD_ALIGN_PARAGRAPH.CENTER

    # =========================================================================
    # B. BAB I: PRE TEST
    # - Judul "Pre Test": Calibri 11 Bold, Level 1 (Indent 0)
    # - Pertanyaan A, B, C... jika diisi
    # - Header "LAMPIRAN" & "Lampiran A, B, dan C"
    # - Gambar lembar jawaban pretest (pretest_images)
    # =========================================================================
    if len(doc.paragraphs) > 27:
        doc.paragraphs[27].text = ""
        pPr = doc.paragraphs[27]._p.pPr
        if pPr is not None:
            numPr = pPr.find(qn('w:numPr'))
            if numPr is not None:
                pPr.remove(numPr)
        doc.paragraphs[27].paragraph_format.left_indent = Cm(0)
        doc.paragraphs[27].paragraph_format.right_indent = Cm(0)
        doc.paragraphs[27].paragraph_format.first_line_indent = Cm(0)
        doc.paragraphs[27].paragraph_format.space_before = Pt(6)
        doc.paragraphs[27].paragraph_format.space_after = Pt(4)
        run_pt_title = doc.paragraphs[27].add_run("Pre Test")
        format_font(run_pt_title, size=11, name="Calibri", bold=True)
        doc.paragraphs[27].alignment = WD_ALIGN_PARAGRAPH.LEFT

    # Bersihkan paragraf lama template (p28..p34)
    for i in range(28, min(35, len(doc.paragraphs))):
        doc.paragraphs[i].text = ""
        pPr = doc.paragraphs[i]._p.pPr
        if pPr is not None:
            numPr = pPr.find(qn('w:numPr'))
            if numPr is not None:
                pPr.remove(numPr)

    # Hapus seluruh tabel lama template dan paragraf legacy template (>= 35)
    for tbl in list(doc.tables):
        tbl._element.getparent().remove(tbl._element)

    while len(doc.paragraphs) > 35:
        p_rem = doc.paragraphs[-1]
        p_rem._element.getparent().remove(p_rem._element)

    # Ambil pertanyaan Pretest
    pretest_q_raw = user_input.get('pretest_q') or user_input.get('pretestQ') or ""
    raw_lines = [q.strip() for q in str(pretest_q_raw).split("\n") if q.strip()]

    # Tulis pertanyaan Pretest (A., B., C., ...)
    letters_used = []
    p_cur_idx = 28
    for idx_q, q_item in enumerate(raw_lines):
        letter = chr(65 + idx_q) if idx_q < 26 else f"Q{idx_q+1}"
        letters_used.append(letter)
        cleaned = clean_question_text(q_item)
        p_q = doc.paragraphs[p_cur_idx] if len(doc.paragraphs) > p_cur_idx else doc.add_paragraph()
        p_cur_idx += 1
        p_q.text = ""
        p_q.paragraph_format.left_indent = Cm(0.5)
        p_q.paragraph_format.right_indent = Cm(0)
        p_q.paragraph_format.first_line_indent = Cm(0)
        p_q.paragraph_format.space_before = Pt(2)
        p_q.paragraph_format.space_after = Pt(2)
        p_q.paragraph_format.line_spacing = 1.15
        r_qk = p_q.add_run(f"{letter}. {cleaned}")
        format_font(r_qk, size=11, name="Calibri", bold=False)

    if pretest_images:
        # Tampilkan Sub-header LAMPIRAN jika ada pertanyaan
        if raw_lines:
            p_lamp_title = doc.paragraphs[p_cur_idx] if len(doc.paragraphs) > p_cur_idx else doc.add_paragraph()
            p_cur_idx += 1
            p_lamp_title.text = ""
            p_lamp_title.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_lamp_title.paragraph_format.left_indent = Cm(0)
            p_lamp_title.paragraph_format.space_before = Pt(6)
            p_lamp_title.paragraph_format.space_after = Pt(1)
            r_lt = p_lamp_title.add_run("LAMPIRAN")
            format_font(r_lt, size=11, name="Calibri", bold=False)

            p_lamp_sub = doc.paragraphs[p_cur_idx] if len(doc.paragraphs) > p_cur_idx else doc.add_paragraph()
            p_cur_idx += 1
            p_lamp_sub.text = ""
            p_lamp_sub.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_lamp_sub.paragraph_format.left_indent = Cm(0)
            p_lamp_sub.paragraph_format.space_before = Pt(0)
            p_lamp_sub.paragraph_format.space_after = Pt(6)
            if len(letters_used) == 1:
                lamp_label = f"Lampiran {letters_used[0]}"
            elif len(letters_used) == 2:
                lamp_label = f"Lampiran {letters_used[0]} dan {letters_used[1]}"
            else:
                lamp_label = f"Lampiran {', '.join(letters_used[:-1])}, dan {letters_used[-1]}"
            r_ls = p_lamp_sub.add_run(lamp_label)
            format_font(r_ls, size=10, name="Calibri", italic=True)

        # Gambar lembar pretest pertama di Halaman 2
        p_img_box = doc.paragraphs[p_cur_idx] if len(doc.paragraphs) > p_cur_idx else doc.add_paragraph()
        p_cur_idx += 1
        p_img_box.paragraph_format.left_indent = Cm(0)
        p_img_box.paragraph_format.space_before = Pt(4)
        p_img_box.paragraph_format.space_after = Pt(4)
        p_img_box.paragraph_format.keep_with_next = True
        # Jika ada pertanyaan di atas, batasi tinggi agar tetap 1 halaman
        max_h = 5.0 if raw_lines else 6.8
        insert_image_proportional(p_img_box, pretest_images[0]["path"], max_w_in=5.8, max_h_in=max_h)

        p_cap_box = doc.paragraphs[p_cur_idx] if len(doc.paragraphs) > p_cur_idx else doc.add_paragraph()
        p_cur_idx += 1
        p_cap_box.alignment = WD_ALIGN_PARAGRAPH.CENTER
        p_cap_box.paragraph_format.space_before = Pt(2)
        p_cap_box.paragraph_format.space_after = Pt(6)
        clean_c = clean_caption_text(pretest_images[0].get("caption", ""))
        cap_text = clean_c if clean_c else "Jawaban PreTest Lembar 1"
        r_cap = p_cap_box.add_run(f"Gambar 1.1: {cap_text}")
        format_font(r_cap, size=10, name="Calibri", italic=True)

        # Jika ada lembar tambahan (gambar ke-2 dst):
        for idx_pi, p_img in enumerate(pretest_images[1:], start=2):
            p_pb_lamp = doc.add_paragraph()
            p_pb_lamp.paragraph_format.space_before = Pt(0)
            p_pb_lamp.paragraph_format.space_after = Pt(0)
            p_pb_lamp.add_run().add_break(WD_BREAK.PAGE)

            p_extra_box = doc.add_paragraph()
            p_extra_box.paragraph_format.keep_with_next = True
            insert_image_proportional(p_extra_box, p_img["path"], max_w_in=5.8, max_h_in=6.8)

            p_extra_cap = doc.add_paragraph()
            p_extra_cap.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_extra_cap.paragraph_format.space_before = Pt(2)
            p_extra_cap.paragraph_format.space_after = Pt(6)
            clean_c2 = clean_caption_text(p_img.get("caption", ""))
            cap_text2 = clean_c2 if clean_c2 else f"Jawaban PreTest Lembar {idx_pi}"
            r_cap2 = p_extra_cap.add_run(f"Gambar 1.{idx_pi}: {cap_text2}")
            format_font(r_cap2, size=10, name="Calibri", italic=True)

        # Bersihkan sisa paragraf template di range awal jika ada
        for i in range(p_cur_idx, min(35, len(doc.paragraphs))):
            doc.paragraphs[i].text = ""

    # =========================================================================
    # C. BAB II: HASIL PRAKTIKUM
    # - Level 1: II. Hasil Praktikum (Calibri 11 Bold, left_indent = 0)
    # - Level 2: 2.1 Hasil Praktikum (Calibri 11 Bold, left_indent = 0.5 cm)
    #   - Intro langkah kerja / implementasi
    #   - Interleaving Kode Program & Screenshot Evaluasi:
    #       Kode Program 2.{c_idx} {title}
    #       Tabel Kode 2 Kolom Bernomor Baris
    #       Penjelasan Kode Program
    #       Gambar 2.{l_idx} {caption}
    #       Pembahasan Screenshot & Luaran Terminal
    # - Level 2: 2.2 Ulasan Praktikum (Calibri 11 Bold, left_indent = 0.5 cm)
    #   - Paragraf Ulasan Praktikum (5 Pilar atau refleksi humanized)
    # =========================================================================
    pb_lap = doc.add_paragraph()
    pb_lap.paragraph_format.space_before = Pt(0)
    pb_lap.paragraph_format.space_after = Pt(0)
    pb_lap.add_run().add_break(WD_BREAK.PAGE)

    p_hp = doc.add_paragraph()
    p_hp.paragraph_format.left_indent = Cm(0)
    p_hp.paragraph_format.space_before = Pt(6)
    p_hp.paragraph_format.space_after = Pt(4)
    r_hp = p_hp.add_run("II. Hasil Praktikum")
    format_font(r_hp, size=11, name="Calibri", bold=True)

    # Sub-bab 2.1 Hasil Praktikum
    p_sub21 = doc.add_paragraph()
    p_sub21.paragraph_format.left_indent = Cm(0.5)
    p_sub21.paragraph_format.space_before = Pt(6)
    p_sub21.paragraph_format.space_after = Pt(3)
    r_sub21 = p_sub21.add_run("2.1 Hasil Praktikum")
    format_font(r_sub21, size=11, name="Calibri", bold=True)

    laprak_intro_raw = user_input.get('laprak_intro') or user_input.get('laprakIntro') or ""
    intro_p_text = str(laprak_intro_raw).strip() or f"Berikut merupakan hasil dan langkah-langkah implementasi praktikum pada materi {materi.strip()}:"
    add_clean_justified_paragraphs(doc, intro_p_text, space_before=Pt(2), space_after=Pt(4), left_indent=Cm(0.5), first_line_indent=Cm(0.75))

    # 1. Render Seluruh Kode Program Praktikum
    if laprak_codes:
        for c_idx, c_item in enumerate(laprak_codes, start=1):
            c_title = c_item.get("title", f"Program {c_idx}")
            clean_title = clean_caption_text(c_title) or f"Program {c_idx}"

            p_ct = doc.add_paragraph()
            p_ct.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_ct.paragraph_format.space_before = Pt(8)
            p_ct.paragraph_format.space_after = Pt(3)
            p_ct.paragraph_format.keep_with_next = True
            r_ct = p_ct.add_run(f"Kode Program 2.{c_idx} {clean_title}")
            format_font(r_ct, size=11, name="Calibri", bold=True)

            create_code_table(doc, c_item.get("code", ""), width_cm=14.0, left_indent_cm=0.5)

            c_desc = str(c_item.get("description") or "").strip()
            if c_desc:
                add_clean_justified_paragraphs(doc, c_desc, space_before=Pt(3), space_after=Pt(4), left_indent=Cm(0.5), first_line_indent=Cm(0.75))

    # 2. Render Seluruh Tangkapan Layar & Pembahasan Output Praktikum
    if laprak_images:
        for l_idx, l_img in enumerate(laprak_images, start=1):
            p_img_l = doc.add_paragraph()
            p_img_l.paragraph_format.keep_with_next = True
            p_img_l.paragraph_format.space_before = Pt(6)
            p_img_l.paragraph_format.space_after = Pt(2)
            insert_image_proportional(p_img_l, l_img["path"], max_w_in=5.5, max_h_in=4.8)

            p_cap_l = doc.add_paragraph()
            p_cap_l.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_cap_l.paragraph_format.space_before = Pt(2)
            p_cap_l.paragraph_format.space_after = Pt(4)
            p_cap_l.paragraph_format.keep_with_next = True
            clean_c = clean_caption_text(l_img.get("caption", ""))
            cap_l = clean_c if clean_c else f"Hasil Eksekusi Program {l_idx}"
            r_cap_l = p_cap_l.add_run(f"Gambar 2.{l_idx} {cap_l}")
            format_font(r_cap_l, size=10, name="Calibri", italic=True)

            exp_text = str(l_img.get("explanation") or "").strip()
            if not exp_text:
                exp_text = f"Berdasarkan tangkapan layar Gambar 2.{l_idx}, program berhasil dieksekusi melalui terminal konsol dengan luaran terstruktur yang memverifikasi kebenaran algoritma."
            add_clean_justified_paragraphs(doc, exp_text, space_before=Pt(2), space_after=Pt(6), left_indent=Cm(0.5), first_line_indent=Cm(0.75))
    elif not laprak_codes:
        p_empty = doc.add_paragraph()
        p_empty.paragraph_format.left_indent = Cm(0.5)
        r_em = p_empty.add_run("Implementasi dan pengujian program telah selesai dilaksanakan sesuai modul praktikum.")
        format_font(r_em, size=11, name="Calibri")

    # Sub-bab 2.2 Ulasan Praktikum
    p_sub22 = doc.add_paragraph()
    p_sub22.paragraph_format.left_indent = Cm(0.5)
    p_sub22.paragraph_format.space_before = Pt(10)
    p_sub22.paragraph_format.space_after = Pt(3)
    r_sub22 = p_sub22.add_run("2.2 Ulasan Praktikum")
    format_font(r_sub22, size=11, name="Calibri", bold=True)

    laprak_ulasan_raw = user_input.get('laprak_ulasan') or user_input.get('laprakUlasan') or ""
    ulasan_str = str(laprak_ulasan_raw).strip()
    if not ulasan_str:
        laprak_an = str(user_input.get('laprak_analisis') or user_input.get('laprakAnalisis') or "").strip()
        if laprak_an:
            ulasan_str = laprak_an
        else:
            ulasan_str = (
                "Berdasarkan hasil pelaksanaan praktikum pada modul ini, implementasi program telah berhasil dieksekusi dan diuji dengan baik. "
                "Pemahaman terhadap struktur data, alur eksekusi fungsi, dan pemrosesan masukan memberikan wawasan mendalam mengenai efisiensi komputasi algoritma yang diterapkan."
            )

    blocks = [b.strip() for b in re.split(r'\n{2,}|\r\n\r\n', ulasan_str) if b.strip()]
    if not blocks or len(blocks) <= 1:
        blocks = [b.strip() for b in ulasan_str.split("\n") if b.strip()]

    for block in blocks:
        m_head = re.match(r'^(\d+\.\s*[^:\n]+:)\s*([\s\S]*)', block)
        if m_head:
            heading_txt = m_head.group(1).strip() + " "
            body_txt = m_head.group(2).strip()
            p_ul = doc.add_paragraph()
            p_ul.paragraph_format.left_indent = Cm(0.5)
            p_ul.paragraph_format.first_line_indent = Cm(0.5)
            p_ul.paragraph_format.space_before = Pt(2)
            p_ul.paragraph_format.space_after = Pt(4)
            p_ul.paragraph_format.line_spacing = 1.15
            p_ul.alignment = WD_ALIGN_PARAGRAPH.JUSTIFY
            r_head = p_ul.add_run(heading_txt)
            format_font(r_head, size=11, name="Calibri", bold=True)
            r_body = p_ul.add_run(re.sub(r'[ \t]+', ' ', body_txt))
            format_font(r_body, size=11, name="Calibri", bold=False)
        else:
            add_clean_justified_paragraphs(doc, block, space_before=Pt(2), space_after=Pt(4), left_indent=Cm(0.5), first_line_indent=Cm(0.75))

    # =========================================================================
    # D. BAB III: POST TEST
    # - Level 1: III. Post Test (Calibri 11 Bold, left_indent = 0)
    # - Level 2: Sub-bab A..C (Calibri 11 Bold, left_indent = 0.5 cm)
    #   A. Tujuan Pembuatan Program (Indent 0.5 cm, first_line 0.75 cm)
    #   B. Implementasi Kode Program (Tabel 14.0 cm, left_indent = 0.5 cm)
    #   C. Implementasi Screenshot (Gambar & Caption terpusat, pembahasan indent 0.5 cm)
    # =========================================================================
    pb_post = doc.add_paragraph()
    pb_post.paragraph_format.space_before = Pt(0)
    pb_post.paragraph_format.space_after = Pt(0)
    pb_post.add_run().add_break(WD_BREAK.PAGE)

    p_post_h = doc.add_paragraph()
    p_post_h.paragraph_format.left_indent = Cm(0)
    p_post_h.paragraph_format.space_before = Pt(6)
    p_post_h.paragraph_format.space_after = Pt(4)
    r_post_h = p_post_h.add_run("III. Post Test")
    format_font(r_post_h, size=11, name="Calibri", bold=True)

    # A. Tujuan Pembuatan Program (Level 2: Indent 0.5 cm)
    p_pt_tj = doc.add_paragraph()
    p_pt_tj.paragraph_format.left_indent = Cm(0.5)
    p_pt_tj.paragraph_format.space_before = Pt(6)
    p_pt_tj.paragraph_format.space_after = Pt(2)
    r_pt_tj = p_pt_tj.add_run("A. Tujuan Pembuatan Program")
    format_font(r_pt_tj, size=11, name="Calibri", bold=True)

    posttest_tujuan_raw = user_input.get('posttest_tujuan') or user_input.get('posttestTujuan') or ""
    tj_lines = [t.strip() for t in str(posttest_tujuan_raw).split("\n") if t.strip()]
    if not tj_lines:
        tj_lines = [
            "Tujuan dari pembuatan program tugas mandiri / posttest ini adalah untuk memperdalam pemahaman mengenai materi praktikum yang telah dipelajari.",
            "Melalui program ini, mahasiswa dapat menguji secara mandiri penyelesaian studi kasus dengan implementasi algoritma yang efisien."
        ]

    for t_item in tj_lines:
        add_clean_justified_paragraphs(doc, t_item, space_before=Pt(2), space_after=Pt(4), left_indent=Cm(0.5), first_line_indent=Cm(0.75))

    # B. Implementasi Kode Program (Level 2: Indent 0.5 cm)
    p_pt_kp = doc.add_paragraph()
    p_pt_kp.paragraph_format.left_indent = Cm(0.5)
    p_pt_kp.paragraph_format.space_before = Pt(8)
    p_pt_kp.paragraph_format.space_after = Pt(2)
    r_pt_kp = p_pt_kp.add_run("B. Implementasi Kode Program")
    format_font(r_pt_kp, size=11, name="Calibri", bold=True)

    if posttest_codes:
        for cp_idx, cp_item in enumerate(posttest_codes, start=1):
            clean_cp_title = clean_caption_text(cp_item.get("title", f"Program Posttest {cp_idx}")) or f"Program Posttest {cp_idx}"
            p_cpt = doc.add_paragraph()
            p_cpt.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_cpt.paragraph_format.space_before = Pt(6)
            p_cpt.paragraph_format.space_after = Pt(2)
            p_cpt.paragraph_format.keep_with_next = True
            r_cpt = p_cpt.add_run(f"Kode Program 3.{cp_idx} {clean_cp_title}")
            format_font(r_cpt, size=11, name="Calibri", bold=True)

            create_code_table(doc, cp_item.get("code", ""), width_cm=14.0, left_indent_cm=0.5)

            cp_desc = str(cp_item.get("description") or "").strip()
            if cp_desc:
                add_clean_justified_paragraphs(doc, cp_desc, space_before=Pt(3), space_after=Pt(4), left_indent=Cm(0.5), first_line_indent=Cm(0.75))
    else:
        p_c_empty = doc.add_paragraph()
        p_c_empty.paragraph_format.left_indent = Cm(0.5)
        r_ce = p_c_empty.add_run("Program tugas mandiri posttest telah diselesaikan dan diverifikasi sesuai kriteria modul praktikum.")
        format_font(r_ce, size=11, name="Calibri")

    # C. Implementasi Screenshot (Level 2: Indent 0.5 cm)
    p_pt_is = doc.add_paragraph()
    p_pt_is.paragraph_format.left_indent = Cm(0.5)
    p_pt_is.paragraph_format.space_before = Pt(10)
    p_pt_is.paragraph_format.space_after = Pt(2)
    r_pt_is = p_pt_is.add_run("C. Implementasi Screenshot")
    format_font(r_pt_is, size=11, name="Calibri", bold=True)

    if posttest_images:
        for pi_idx, pi_img in enumerate(posttest_images, start=1):
            p_img_p = doc.add_paragraph()
            p_img_p.paragraph_format.keep_with_next = True
            p_img_p.paragraph_format.space_before = Pt(6)
            p_img_p.paragraph_format.space_after = Pt(2)
            insert_image_proportional(p_img_p, pi_img["path"], max_w_in=5.5, max_h_in=4.8)

            p_cap_p = doc.add_paragraph()
            p_cap_p.alignment = WD_ALIGN_PARAGRAPH.CENTER
            p_cap_p.paragraph_format.space_before = Pt(2)
            p_cap_p.paragraph_format.space_after = Pt(4)
            p_cap_p.paragraph_format.keep_with_next = True
            clean_c = clean_caption_text(pi_img.get("caption", ""))
            cap_p = clean_c if clean_c else f"Hasil Output PostTest {pi_idx}"
            r_cap_p = p_cap_p.add_run(f"Gambar 3.{pi_idx} {cap_p}")
            format_font(r_cap_p, size=10, name="Calibri", italic=True)

            exp_p_text = str(pi_img.get("explanation") or "").strip()
            if not exp_p_text:
                exp_p_text = f"Berdasarkan tangkapan layar Gambar 3.{pi_idx}, alur eksekusi program tugas mandiri posttest berjalan secara independen untuk mengolah data kasus uji. Luaran terminal membuktikan bahwa keluaran program telah memenuhi kriteria spesifikasi masalah tanpa mengalami galat eksekusi."

            add_clean_justified_paragraphs(doc, exp_p_text, space_before=Pt(2), space_after=Pt(6), left_indent=Cm(0.5), first_line_indent=Cm(0.75))

    # Re-verify A4 and uniform 3.0cm margins on all sections before saving
    apply_a4_and_margins(doc)
    custom_name = user_input.get('final_filename') or user_input.get('finalFilename')
    if custom_name:
        clean_name = re.sub(r'[^a-zA-Z0-9_-]', '_', os.path.splitext(custom_name)[0].strip())
    else:
        sanitized_materi = re.sub(r'[^a-zA-Z0-9_-]', '_', materi.strip())
        timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        clean_name = f"Laporan_{sanitized_materi}_{timestamp}"

    def is_path_writable(target_path):
        if not os.path.exists(target_path):
            try:
                with open(target_path, 'a'):
                    pass
                try:
                    os.remove(target_path)
                except OSError:
                    pass
                return True
            except (PermissionError, OSError):
                return False
        try:
            with open(target_path, 'r+b'):
                return True
        except (PermissionError, OSError):
            return False

    def resolve_available_filepaths(output_dir, base_clean_name):
        name = base_clean_name
        counter = 1
        while True:
            d_name = f"{name}.docx"
            p_name = f"{name}.pdf"
            d_path = os.path.join(output_dir, d_name)
            p_path = os.path.join(output_dir, p_name)

            if is_path_writable(d_path) and is_path_writable(p_path):
                return d_name, p_name, d_path, p_path

            name = f"{base_clean_name}_({counter})"
            counter += 1

    docx_filename, pdf_filename, docx_path, pdf_path = resolve_available_filepaths(OUTPUT_DIR, clean_name)

    # Save DOCX with fallback if locked
    try:
        doc.save(docx_path)
    except PermissionError:
        ts = datetime.now().strftime("%Y%m%d_%H%M%S")
        clean_name = f"{clean_name}_{ts}"
        docx_filename = f"{clean_name}.docx"
        pdf_filename = f"{clean_name}.pdf"
        docx_path = os.path.join(OUTPUT_DIR, docx_filename)
        pdf_path = os.path.join(OUTPUT_DIR, pdf_filename)
        doc.save(docx_path)

    # Convert to PDF via Word COM Automation
    pdf_created = convert_docx_to_pdf(docx_path, pdf_path)

    result = {
        "success": True,
        "filename": docx_filename,
        "docxPath": f"/outputs/{docx_filename}",
        "pdfPath": f"/outputs/{pdf_filename}" if pdf_created else None,
        "fullDocxPath": docx_path,
        "fullPdfPath": pdf_path if pdf_created else None
    }
    return result

if __name__ == "__main__":
    input_data = None
    
    if len(sys.argv) > 1:
        raw_arg = sys.argv[1].strip()
        if os.path.isfile(raw_arg):
            with open(raw_arg, "r", encoding="utf-8") as f:
                input_data = json.load(f)
        else:
            try:
                input_data = json.loads(raw_arg)
            except Exception:
                pass

    if not input_data and "GENERATOR_INPUT" in os.environ:
        try:
            input_data = json.loads(os.environ["GENERATOR_INPUT"])
        except Exception:
            pass

    if not input_data:
        input_data = {
            "nama_laporan": "Praktikum Strategi Algoritma",
            "materi": "PRAKTIKUM 1: KOMPLEKSITAS ALGORITMA",
            "tanggal": "Senin 13 April 2026 07.00-08.30",
            "tempat": "Laboratorium Basis Data",
            "nama_mahasiswa": "Rafi Satya Prayoga",
            "nim": "2400018208",
            "kelas": "C",
            "final_filename": "Laporan_Uji_Coba"
        }

    res = generate_report(input_data)
    print(json.dumps(res))
