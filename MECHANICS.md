# StatGraph — rules read from the original program

Source: `D:\statgraph\statgraph.exe` (StatGraph 1.0.0.0, F. Bruyère, VB.NET WinForms, .NET 4,
sha256 41e93324…0747).

## How it was decompiled
- Native pass (Ghidra, Deep mode): the program has a single native function,
  `entry @ 0x74d6be`, whose pseudo-C is only `_CorExeMain();` — the hand-off to the .NET
  runtime (evidence ev_3c974ba5…). Its texts are .NET user strings (e.g. "Bilan complet :
  système résoluble" at file offset 0x3495d1, ev_a8d23e9e…), so native string search finds none.
- All real code is .NET IL. Every method body (424 methods) was decoded with
  managed_members_list (ev_05c98a8d…) and turned into readable pseudocode.
- Addresses below are .NET method tokens and code RVAs: `Type::Method [token @ rva]`.

## Data — `Form1::.ctor [0x060000ce @ 0x31f544]`
- Up to 10 actions `Trace[1..10]` (index 0 holds the background image path): centre `Coords`,
  direction point `Pt2`, `Dir` (direction known), `IntensiteC` (intensity known), `Intensite` (N),
  `Sens` (reversed sense), `Commentaire`, `PtExt` (vector tip), `CheckPT`, `CheckMove`.
- Up to 100 complementary drawings `TraceCompl[1..100]`: type 1 point (`P.n`), 2 line (`L.n`),
  4 vector (`V.n`), pen colour (default black).
- `ListeResult[i]`: `connu` (given in the bilan) and `index` (associated V vector).

## Drawing — `Form1::majgraph [0x060000cd @ 0x31ab10]`
- White background; image at (HScroll−500, 30+VScroll−500), size × (1+ValZoom/20).
- Action centre: blue cross ±10 px; selected: red double cross ±7 px.
- Direction known, intensity unknown: blue line through the centre (±10000 px).
- Label (brown): `Action.i : <commentaire>`, plus `<I> N` when intensity and direction are known
  and I ≠ 0.
- Vector: centre + unit(Pt2−Coords) × (Sens ? −1 : +1) × I × scale; brown pen width 3; arrow head
  two 10 px strokes at θ±45° (θ = |atan(slope)|).
- scale (px per N) = TrackBar1^1.5 / 3000 (IL: `ldc.r8 1.5`, `ldc.r8 3000`).
- Complementary point: ±10 px cross; line: dashed, pen 1, ±5 cross at its first point (red ±2
  when selected); vector: like an action (sense +1), pen 1, label `Action.k / <I> N` when
  associated to action k.
- Snap marker: green ±2 double cross.

## Echelle — `Form1::TrackBar2_Scroll [0x0600010f @ 0x338c40]`, `Form1::InitializeComponent [0x06000056 @ 0x31767c]`
- TrackBar1 = round(10^(TrackBar2/10)); TrackBar2 0..45, default 40 → TrackBar1 = 10000.

## Mouse — `Form1_MouseClick [0x060000d1 @ 0x31f8cc]`, `Form1_MouseMove [0x060000d4 @ 0x32718c]`, `Form1_MouseDown [0x060000d3 @ 0x3265b0]`, `Form1_MouseUp [0x060000d5 @ 0x32cc1c]`, `Form1_MouseDoubleClick [0x060000d2 @ 0x3262a0]`
- Pick/snap tolerance: |dx| < 4 and |dy| < 4 px on centres, tips (PtExt) and complementary points.
- Lines picked within 4 px (|slope| < 1: vertical distance; else horizontal); vertical when
  |Pt2.x−Coords.x| < 5; mouse-down on a line uses ±6 px for vertical lines.
- Drag in idle state moves a centre/point/line keeping its direction; right click asks to delete.
- Tools (status texts Etat0..Etat20):
  Point (Etat5) · Droite par 2 points (Etat6→7) · Droite parallèle (Etat8: copy of a line/action
  direction offset +10 px) · Copie de vecteur (Etat11: click the **centre** of an action with a
  known intensity or of a V vector; copy at +10 px; for an action with Sens the copy's Pt2 is
  mirrored: Pt2' = 2·C − Pt2 + 10; intensity copied unchanged) · Vecteur par 2 points
  (Etat13→14: I = length × 3000 / TrackBar1^1.5) · Nouveau vecteur (Etat12 module box →
  Etat9 → Etat10) · Droites inclinées (Etat18 apex → Etat19 axis; lines at axis ± half-angle
  (degrees × 0.017453292519943295), length 1000) · Associer (Etat17: click a V vector's origin).
- Limits: 10 actions, 100 complementary drawings.
- `Form1::Button6_Click [0x060000e3 @ 0x32e988]`: module = int(text), 10 when not a number.

## Action box — `Form2` handlers
- `RadioButton1_CheckedChanged [0x0600013d @ 0x33a608]` Horizontale: Pt2 = (Pt2bis.x, C.y), Dir.
- `RadioButton2_CheckedChanged [0x0600013e @ 0x33a704]` Verticale: Pt2 = (C.x, Pt2bis.y), Dir.
- `RadioButton4_CheckedChanged [0x06000140 @ 0x33a840]` Inconnue: Dir off, result cleared.
- `RadioButton7_CheckedChanged [0x0600013c @ 0x33a448]` Intensité connue: result = (connu, self)
  when the direction is known.
- `Button1_Click [0x06000141 @ 0x33a998]` Sens toggle; `TextBox1_TextChanged [0x06000142 @ 0x33aa30]`.
- `Button3_Click [0x06000147 @ 0x33ab50]` Valider in exercise mode: same Dir, IntensiteC and
  intensity; direction unit vectors within 0.1 (signs ignored when intensity unknown).

## Bilan analysis — `Form4::ouverture [0x06000162 @ 0x33c6b8]`, `Form1::Timer1_Tick [0x06000115 @ 0x338e90]` (600 ms)
- unknowns = dirOnly + 2 × (n − dirOnly − known), known = IntensiteC & Dir, dirOnly = !IntensiteC & Dir.
- n = 0/1 "Bilan incomplet" (red); n = 2: both known "Bilan complet sous condition" (blue), both
  unknown "Bilan incomplet" (red); n ≥ 3: = 3 "Bilan complet : système résoluble" (green),
  > 3 "Bilan incomplet : trop d'inconnues" (red), < 3 "Bilan complet mais pas forcément statique" (blue).

## Resolution — `Form1::CorrectionAuto [0x060000f3 @ 0x331604]`
- Known force F = I × (Sens ? +1 : −1) × (C − Pt2)/|C − Pt2|; moment M = Fx·Cy − Fy·Cx.
- Direction-only unknown: column (ux, uy, ux·Cy − uy·Cx), u = (C − Pt2)/|C − Pt2|.
- Pin: columns X (1, 0, Cy), Y (0, 1, −Cx). Solvable with 1 direction-only unknown (+ pin) or
  3 direction-only unknowns, else "Systeme non résoluble tel quel...". ΣFx = ΣFy = ΣM = 0.
- Teacher report: `Action : k intensité = round(10|F|)/10 N`, `Erreur relative :
  round(1000·||F|−|V||/|F|)/10 %`. Student: sum of errors; < 5 "Bonne précision", < 20
  "Précision grossière, il faut faire mieux.", else " Précision insuffisante ou résolution fausse !".

## Teacher mode
- `My.MySettings::get_mdp [0x060001a6 @ 0x315d10]` default "CORRECTION";
  `Form5::Button1_Click [0x0600016d @ 0x33ce70]` checks it.
- `Form1::comparaison [0x060000f1 @ 0x330c74]`: placement ±6 px, definition (Dir/IntensiteC),
  intensity ratios 0.9–1.1 and 0.8–1.2; `Form1::OpenXMLC [0x060000ef @ 0x3303a8]` loads the corrigé.
- `Form1::exoverifpos [0x06000109 @ 0x337d68]`: centres within 10 px; triggered in
  `Form1_MouseClick` when the click count equals the literal 3 (original quirk, kept).

## Image layout — `Form8::ReCalcTrace [0x0600019b @ 0x33e644]`, `Form8::Button2_Click/Button3_Click [0x0600019a/0x06000199]`
- Scrollbars 500..1000; each −/+ changes ValZoom by 1; drawings follow:
  x' = x + x·dz/20 + ΔH, y' = y + (y−30)·dz/20 + ΔV.

## Files — `Form1::SaveXML [0x060000ea @ 0x32f198]`, `Form1::OpenXML [0x060000eb @ 0x32f66c]`
- `StatGraph(version=0.0)` › `BAME/ACTION` (0..n; PT2X, PT2Y, COORDX, COORDY, DIR, INTENSITE,
  INTENSITEC, COMMENTAIRE, SENS, IMAGE), `TRACEANNEXE/ELEMENT` (…, TYPE, INTENSITE, SENS, COUL),
  `CARACTERISTIQUE/COMPTEURS` (compteurPT, compteurTC, echelle, hscroll, vscroll, zoom),
  `RESULTAT/ACTION` (CONNU, INDES). Booleans True/False; decimals with the French comma.

## Printing — `Form1::PrintDocument1_PrintPage [0x060000f8 @ 0x334df4]`, `Form6`
- With "Tracés de l'exercice à l'écran" ticked, the page holds the image and all drawings at
  their screen positions (same rules as majgraph).
- Then the title `STATGRAPH                le <date dd/mm/yyyy>` in Arial 12 bold italic (Form7.Font)
  at x = 10, y = image height × (1 + ValZoom/20) + (VScroll − 500), or 10 without an image.
- "Bilan du corrigé" (teacher only) runs comparaison() but its report is not printed (original
  behaviour, kept).
- This build prints a picture of that page through Windows' print command.

## Not reproduced exactly (estimated)
- Torsor text layout in the resolution report: approximate column spacing.
- Help file: a short built-in help instead of the embedded CHM.

## Cursor magnifier — `Form1::Button12_Click`, `ZoomDuCurseurToolStripMenuItem_Click`, `Form1_FormClosing`
- Starts LoupeCurseur.exe from StatGraph's own folder (Application.StartupPath); the copy it
  started is killed when StatGraph closes. The original wrote the exe from its resources first and
  deleted it on close; this build uses the LoupeCurseur placed beside it (LoupeCurseur.exe on
  Windows, LoupeCurseur on Linux) and never deletes it. If it is missing, only a message is shown.
