"""Direct drawing with no SVG step: about the same amount of work as the inbox example."""
import sys
import cairo

W, H = 430, 884
surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, W, H)
c = cairo.Context(surface)
c.set_source_rgb(1, 1, 1)
c.paint()
c.set_source_rgb(0.17, 0.18, 0.21)
c.set_line_width(1.5)
c.select_font_face("Liberation Sans")
c.set_font_size(14)
for i in range(60):
    x, y = 20 + (i % 4) * 100, 20 + (i // 4) * 56
    c.rectangle(x, y, 90, 46)
    c.stroke()
    c.move_to(x, y)
    c.line_to(x + 90, y + 46)
    c.stroke()
    c.move_to(x + 8, y + 28)
    c.show_text("Label %d" % i)
surface.write_to_png(sys.argv[1])
