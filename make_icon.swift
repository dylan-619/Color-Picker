import Cocoa

let imgPath = "/Users/Dylan/.gemini/antigravity/brain/6f99e603-a933-464c-8b2d-5ece1100df97/color_picker_app_icon_1786540240325.jpg"
guard let image = NSImage(contentsOfFile: imgPath) else {
    print("Failed to load image")
    exit(1)
}

let size = image.size
let targetSize = NSSize(width: 1024, height: 1024)
let newImage = NSImage(size: targetSize)

newImage.lockFocus()

// Clear context to be completely transparent first
NSColor.clear.set()
NSRect(origin: .zero, size: targetSize).fill()

// Apple standard squircle approximation: continuous rounded rectangle
let path = NSBezierPath(roundedRect: NSRect(x: 0, y: 0, width: 1024, height: 1024), xRadius: 226, yRadius: 226)
path.addClip()

// The AI image has a grey background around the squircle.
// By scaling the image up and centering it, we push the grey background outside the 1024x1024 canvas.
// The squircle takes up about 70% of the AI canvas.
// Scale factor ~ 1.45 (1024 / 0.7 = 1462)
let dstWidth: CGFloat = 1462
let dstHeight: CGFloat = 1462
let dstX: CGFloat = (1024 - dstWidth) / 2
let dstY: CGFloat = (1024 - dstHeight) / 2

let dstRect = NSRect(x: dstX, y: dstY, width: dstWidth, height: dstHeight)
let srcRect = NSRect(x: 0, y: 0, width: size.width, height: size.height)

image.draw(in: dstRect, from: srcRect, operation: .sourceOver, fraction: 1.0)

newImage.unlockFocus()

guard let tiffData = newImage.tiffRepresentation,
      let bitmap = NSBitmapImageRep(data: tiffData),
      let pngData = bitmap.representation(using: .png, properties: [:]) else {
    print("Failed to convert to PNG")
    exit(1)
}

let outPath = URL(fileURLWithPath: "app-icon.png")
do {
    try pngData.write(to: outPath)
    print("Successfully generated transparent app-icon.png")
} catch {
    print("Failed to write \(error)")
    exit(1)
}
