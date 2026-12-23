//! Pixel and audio representations checked across encoding boundaries.
// Intermediate sums widen one sample or three byte channels.
#![allow(clippy::arithmetic_side_effects)]
use crate::{
    pcm_decode_i24_le::pcm_decode_i24_le, pcm_encode_i24_le::pcm_encode_i24_le,
    pcm_frame_count::pcm_frame_count, premultiply_rgba::premultiply_rgba,
    rgb_luma_bt601::rgb_luma_bt601, rgba_over_opaque::rgba_over_opaque,
    stereo_pcm_to_mono::stereo_pcm_to_mono, unpremultiply_rgba::unpremultiply_rgba,
};

#[test]
fn packed_signed_audio_preserves_all_bytes_and_rejects_truncated_samples() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[u8; 12]>()
        .for_each(|bytes| {
            let samples = pcm_decode_i24_le(bytes).expect("four complete samples");
            assert_eq!(samples.len(), 4);
            for (sample, raw) in samples.iter().zip(bytes.as_chunks::<3>().0) {
                let value = i32::from(raw[0])
                    + 256 * i32::from(raw[1])
                    + 65536 * i32::from(raw[2].cast_signed());
                assert_eq!(*sample, value);
            }
            assert_eq!(
                pcm_encode_i24_le(&samples).as_deref(),
                Some(bytes.as_slice())
            );
            assert!(pcm_decode_i24_le(&bytes[..11]).is_none());
        });
}

#[test]
fn only_whole_audio_frames_have_a_count() {
    use std::num::NonZeroUsize;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(usize, usize, usize)>()
        .for_each(|&(bytes, c, b)| {
            let channels = NonZeroUsize::new(c).unwrap_or(NonZeroUsize::MIN);
            let size = NonZeroUsize::new(b).unwrap_or(NonZeroUsize::MIN);
            let width = channels.get() as u128 * size.get() as u128;
            let data = bytes as u128;
            let expected = (width <= usize::MAX as u128 && data.is_multiple_of(width))
                .then(|| usize::try_from(data / width).expect("count fits"));
            assert_eq!(pcm_frame_count(bytes, channels, size), expected);
        });
}

#[test]
fn mono_sample_rounds_toward_silence() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[i16; 2]>()
        .for_each(|&[left, right]| {
            let sum = i32::from(left) + i32::from(right);
            let expected = sum / 2;
            assert_eq!(
                stereo_pcm_to_mono(&[[left, right]]),
                [i16::try_from(expected).expect("mean lies between samples")]
            );
        });
}

#[test]
fn premultiplied_channels_match_compositing_over_black() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[u8; 4]>()
        .for_each(|&pixel| {
            let [r, g, b, a] = premultiply_rgba(pixel);
            assert_eq!(a, pixel[3]);
            assert_eq!([r, g, b], rgba_over_opaque(pixel, [0; 3]));
            assert_eq!(
                rgba_over_opaque(pixel, [pixel[0], pixel[1], pixel[2]]),
                pixel[..3]
            );
            let restored = unpremultiply_rgba([r, g, b, a]).expect("valid premultiplied channel");
            assert_eq!(premultiply_rgba(restored), [r, g, b, a]);
            assert_eq!(
                unpremultiply_rgba(pixel).is_some(),
                pixel[..3].iter().all(|&channel| channel <= a)
            );
            assert_eq!(rgb_luma_bt601([a; 3]), a);
        });
}
