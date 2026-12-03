// The reel's labels, drawn with CoreText (an ImageMagick without FreeType
// cannot draw text).
//
// swift tools/reel/label.swift <out.png> <title> <#rrggbb> <width> <height>
//
// A transparent overlay of the shot's size: the title bottom-left, "wibble"
// bottom-right, sized for a 1280 x 720 frame and scaled with it.
import AppKit
import CoreText

let args = CommandLine.arguments
let out = args[1], title = args[2], hex = args[3]
let w = Int(args[4]) ?? 1280, h = Int(args[5]) ?? 720
let k = CGFloat(w) / 1280

func color(_ hex: String) -> CGColor {
    let v = Int(hex.dropFirst(), radix: 16) ?? 0
    return CGColor(srgbRed: CGFloat((v >> 16) & 255) / 255, green: CGFloat((v >> 8) & 255) / 255,
                   blue: CGFloat(v & 255) / 255, alpha: 1)
}

let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0,
                    space: CGColorSpace(name: CGColorSpace.sRGB)!,
                    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
ctx.setShouldAntialias(true)
ctx.setShouldSmoothFonts(false)

func draw(_ text: String, size: CGFloat, weight: NSFont.Weight, x: CGFloat?, right: CGFloat?, alpha: CGFloat) {
    let font = NSFont.systemFont(ofSize: size * k, weight: weight)
    let attrs: [NSAttributedString.Key: Any] = [
        .font: font,
        .foregroundColor: NSColor(cgColor: color(hex).copy(alpha: alpha)!)!,
        .kern: size * k * 0.01,
    ]
    let line = CTLineCreateWithAttributedString(NSAttributedString(string: text, attributes: attrs))
    let width = CTLineGetTypographicBounds(line, nil, nil, nil)
    ctx.textPosition = CGPoint(x: x.map { $0 * k } ?? (CGFloat(w) - right! * k - CGFloat(width)), y: 40 * k)
    CTLineDraw(line, ctx)
}

draw(title, size: 30, weight: .medium, x: 44, right: nil, alpha: 1)
draw("wibble", size: 24, weight: .semibold, x: nil, right: 44, alpha: 0.7)

let image = ctx.makeImage()!
let dest = CGImageDestinationCreateWithURL(URL(fileURLWithPath: out) as CFURL, "public.png" as CFString, 1, nil)!
CGImageDestinationAddImage(dest, image, nil)
CGImageDestinationFinalize(dest)
