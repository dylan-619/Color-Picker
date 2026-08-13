import AppKit

@_cdecl("color_sampler_show")
public func colorSamplerShow(
    callback: @escaping @convention(c) (Bool, UInt8, UInt8, UInt8) -> Void
) {
    DispatchQueue.main.async {
        if #available(macOS 10.15, *) {
            let sampler = NSColorSampler()
            sampler.show { selectedColor in
                guard let color = selectedColor?.usingColorSpace(.sRGB) else {
                    callback(false, 0, 0, 0)
                    return
                }
                let r = UInt8(clamping: Int(color.redComponent * 255.0 + 0.5))
                let g = UInt8(clamping: Int(color.greenComponent * 255.0 + 0.5))
                let b = UInt8(clamping: Int(color.blueComponent * 255.0 + 0.5))
                callback(true, r, g, b)
            }
        } else {
            callback(false, 0, 0, 0)
        }
    }
}
