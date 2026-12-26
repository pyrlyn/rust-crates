//! lz4 (feature `lz4`, crate `lz4_flex`, block format with prepended size).

use crate::{codec_err, expect_header, tagged, Algorithm, Compressor, Error};

/// lz4 compressor. `lz4_flex` has no levels, so there is no level setting.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lz4;

/// Check the size a payload claims before anything is allocated for it.
///
/// The output buffer is allocated from that number, so a damaged 5-byte blob
/// could ask for 4 GiB. An lz4 block expands at most 255 times: one length
/// byte stands for up to 255 bytes of output.
fn check_size(payload: &[u8], limit: usize) -> Result<(), Error> {
    let Some((size, block)) = payload.split_first_chunk::<4>() else {
        return Err(codec_err(Algorithm::Lz4, "the size prefix is cut off"));
    };
    let size = u64::from(u32::from_le_bytes(*size));
    let most = (block.len() as u64).saturating_mul(255);
    if size > most {
        return Err(codec_err(
            Algorithm::Lz4,
            format!("{} bytes cannot expand to {size}", block.len()),
        ));
    }
    if size > limit as u64 {
        return Err(Error::TooLarge {
            algorithm: Algorithm::Lz4,
            limit,
        });
    }
    Ok(())
}

impl Compressor for Lz4 {
    fn algorithm(&self) -> Algorithm {
        Algorithm::Lz4
    }

    fn compress(&self, data: &[u8]) -> Result<Vec<u8>, Error> {
        Ok(tagged(
            Algorithm::Lz4,
            lz4_flex::compress_prepend_size(data),
        ))
    }

    fn decompress_with_limit(&self, data: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
        let payload = expect_header(data, Algorithm::Lz4)?;
        check_size(payload, limit)?;
        lz4_flex::decompress_size_prepended(payload).map_err(|e| codec_err(Algorithm::Lz4, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefixed(size: u32, block_len: usize) -> Vec<u8> {
        let mut payload = size.to_le_bytes().to_vec();
        payload.resize(4 + block_len, 0);
        payload
    }

    #[test]
    fn a_size_the_block_cannot_expand_to_is_refused() {
        let codec = |r: Result<(), Error>| matches!(r, Err(Error::Codec { .. }));
        assert!(codec(check_size(&[0xFF; 4], usize::MAX)));
        assert!(codec(check_size(&prefixed(256, 1), usize::MAX)));
        assert!(codec(check_size(&[1, 2, 3], usize::MAX)));
        assert!(check_size(&prefixed(255, 1), usize::MAX).is_ok());
        assert!(check_size(&prefixed(0, 1), 0).is_ok());
    }

    #[test]
    fn a_size_over_the_limit_is_refused() {
        assert!(check_size(&prefixed(100, 1), 100).is_ok());
        assert!(matches!(
            check_size(&prefixed(100, 1), 99),
            Err(Error::TooLarge { limit: 99, .. })
        ));
    }
}
