from ctypes import CDLL, c_char_p, c_double, c_int, c_void_p
from pathlib import Path

root = Path(__file__).resolve().parents[1]
icons = root / 'src-tauri/icons'
icons.mkdir(exist_ok=True)
rsvg = CDLL('librsvg-2.so.2')
cairo = CDLL('libcairo.so.2')


def bind(function, result, *arguments):
    function.argtypes = arguments
    function.restype = result
    return function


load = bind(rsvg.rsvg_handle_new_from_file, c_void_p, c_char_p, c_void_p)
draw = bind(rsvg.rsvg_handle_render_cairo, c_int, c_void_p, c_void_p)
surface = bind(cairo.cairo_image_surface_create, c_void_p, c_int, c_int, c_int)
create = bind(cairo.cairo_create, c_void_p, c_void_p)
scale = bind(cairo.cairo_scale, None, c_void_p, c_double, c_double)
save = bind(cairo.cairo_surface_write_to_png, c_int, c_void_p, c_char_p)
image = load(bytes(root / 'public/mark.svg'), None)
if not image:
    raise RuntimeError('Cannot load the icon SVG')
for size, filename in [(32, '32x32'), (128, '128x128'), (256, '128x128@2x'), (512, 'icon')]:
    target = surface(0, size, size)
    context = create(target)
    scale(context, size / 512, size / 512)
    if not draw(image, context) or save(target, bytes(icons / (filename + '.png'))):
        raise RuntimeError('Icon rendering failed')
