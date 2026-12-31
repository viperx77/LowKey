# LowKey distribution notices

LowKey is MIT licensed. Third-party files retain their own licenses. Each ZIP contains notices for the components it supplies. The CUDA add-on requires the standard package.

- HTDemucs by Meta Platforms, Inc. and affiliates. See the [original model](https://github.com/facebookresearch/demucs), [StemSplitio CPU export](https://huggingface.co/StemSplitio/htdemucs-onnx) and [FixedSeed GPU export](https://huggingface.co/FixedSeed/lattice-audio). The two ONNX exports use different input contracts. Both are identified as MIT by the publishers. See licenses/demucs-license.txt and dependencies.json.
- Bravura by Steinberg is embedded under SIL OFL 1.1. Mozilla PDF.js is embedded under Apache 2.0. See licenses/OFL.txt and licenses/pdfjs.txt.
- Microsoft DirectML 1.15.4 is included for use with LowKey on Windows. Its terms and notices are in licenses/directml. ONNX Runtime 1.28.0 is linked into the standard application. The CUDA package supplies ONNX Runtime 1.18.0 for CUDA 12. Each includes the corresponding license and notices.
- Rust package notices and links to corresponding sources, including the unmodified MPL 2.0 Symphonia code, are in licenses/rust.txt and gpu/licenses/rust.txt. The CUDA adaptations to charon-audio are included in the [release source](https://github.com/viperx77/LowKey/releases).
- The optional decoder installer retrieves the original vgmstream package directly from upstream. Its documentation and notices are included in that download. NVIDIA CUDA and cuDNN libraries are user-installed separately.
