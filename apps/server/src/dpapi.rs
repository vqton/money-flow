//! Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`) master-key protection (`#5`).

use std::fs;
use std::path::Path;

use uuid::Uuid;

use crate::ServerError;

/// Seals `plaintext` using Windows DPAPI (`CRYPTPROTECT_LOCAL_MACHINE | CRYPTPROTECT_UI_FORBIDDEN`).
///
/// # Errors
///
/// Returns [`ServerError::Config`] if `plaintext` is empty, if DPAPI fails, or on non-Windows hosts.
#[cfg(windows)]
pub fn seal_master_key(plaintext: &[u8]) -> Result<Vec<u8>, ServerError> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_LOCAL_MACHINE, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
    };

    if plaintext.is_empty() {
        return Err(ServerError::Config(
            "master key plaintext must not be empty".to_owned(),
        ));
    }

    let len = u32::try_from(plaintext.len())
        .map_err(|_| ServerError::Config("master key exceeds u32::MAX".to_owned()))?;
    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: len,
        pbData: plaintext.as_ptr().cast_mut(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    // SAFETY: `in_blob` points to valid `plaintext` bytes for the duration of the call;
    // `out_blob` is populated by Windows and freed below via `LocalFree`.
    let ok = unsafe {
        CryptProtectData(
            &raw mut in_blob,
            ptr::null(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            CRYPTPROTECT_LOCAL_MACHINE | CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut out_blob,
        )
    };
    if ok == 0 {
        return Err(ServerError::Io(std::io::Error::last_os_error()));
    }

    // SAFETY: `out_blob.pbData` was allocated by `CryptProtectData` with `cbData` valid bytes.
    let sealed =
        unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize).to_vec() };
    // SAFETY: `out_blob.pbData` must be released with `LocalFree` per Win32 DPAPI docs.
    unsafe {
        LocalFree(out_blob.pbData.cast());
    }
    Ok(sealed)
}

/// Unseals DPAPI-protected ciphertext into plaintext bytes.
///
/// # Errors
///
/// Returns [`ServerError::Config`] or [`ServerError::Io`] if ciphertext is empty/tampered or DPAPI fails.
#[cfg(windows)]
pub fn unseal_master_key(sealed: &[u8]) -> Result<Vec<u8>, ServerError> {
    use std::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
    };

    if sealed.is_empty() {
        return Err(ServerError::Config(
            "sealed master key must not be empty".to_owned(),
        ));
    }

    let len = u32::try_from(sealed.len())
        .map_err(|_| ServerError::Config("sealed master key exceeds u32::MAX".to_owned()))?;
    let mut in_blob = CRYPT_INTEGER_BLOB {
        cbData: len,
        pbData: sealed.as_ptr().cast_mut(),
    };
    let mut out_blob = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };

    // SAFETY: `in_blob` points to valid `sealed` bytes; `out_blob` is populated by Windows
    // and freed below via `LocalFree`.
    let ok = unsafe {
        CryptUnprotectData(
            &raw mut in_blob,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &raw mut out_blob,
        )
    };
    if ok == 0 {
        return Err(ServerError::Io(std::io::Error::last_os_error()));
    }

    // SAFETY: `out_blob.pbData` was allocated by `CryptUnprotectData` with `cbData` valid bytes.
    let plain =
        unsafe { std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize).to_vec() };
    // SAFETY: `out_blob.pbData` must be released with `LocalFree` per Win32 DPAPI docs.
    unsafe {
        LocalFree(out_blob.pbData.cast());
    }
    Ok(plain)
}

/// Non-Windows fallback returning an explicit configuration error.
#[cfg(not(windows))]
pub fn seal_master_key(_plaintext: &[u8]) -> Result<Vec<u8>, ServerError> {
    Err(ServerError::Config(
        "DPAPI master-key sealing is only supported on Windows".to_owned(),
    ))
}

/// Non-Windows fallback returning an explicit configuration error.
#[cfg(not(windows))]
pub fn unseal_master_key(_sealed: &[u8]) -> Result<Vec<u8>, ServerError> {
    Err(ServerError::Config(
        "DPAPI master-key unsealing is only supported on Windows".to_owned(),
    ))
}

/// Loads a DPAPI-sealed 32-byte master key from `path`, or initializes and seals a new one if missing.
///
/// # Errors
///
/// Returns [`ServerError::Io`] or [`ServerError::Config`] on filesystem, DPAPI, or key-length errors.
pub fn load_or_init_master_key(path: &Path) -> Result<[u8; 32], ServerError> {
    if path.exists() {
        let sealed = fs::read(path)?;
        let plain = unseal_master_key(&sealed)?;
        let key: [u8; 32] = plain.try_into().map_err(|_| {
            ServerError::Config("unsealed master key must be exactly 32 bytes".to_owned())
        })?;
        return Ok(key);
    }

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let mut key = [0_u8; 32];
    key[..16].copy_from_slice(Uuid::new_v4().as_bytes());
    key[16..].copy_from_slice(Uuid::new_v4().as_bytes());

    let sealed = seal_master_key(&key)?;
    fs::write(path, sealed)?;
    Ok(key)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn dpapi_round_trip_and_tamper_detection() {
        let secret = [0x5A_u8; 32];
        let mut sealed = seal_master_key(&secret).expect("seal");
        assert_ne!(sealed.as_slice(), &secret);

        let unsealed = unseal_master_key(&sealed).expect("unseal");
        assert_eq!(unsealed.as_slice(), &secret);

        let mid = sealed.len() / 2;
        sealed[mid] ^= 0xFF;
        assert!(unseal_master_key(&sealed).is_err());
    }

    #[test]
    fn load_or_init_master_key_persists_dpapi_ciphertext() {
        let dir = tempdir().expect("tempdir");
        let key_path = dir.path().join("secrets").join("master.key");

        let k1 = load_or_init_master_key(&key_path).expect("init key");
        let on_disk = fs::read(&key_path).expect("read sealed");
        assert!(on_disk.len() > 32);
        assert_ne!(on_disk.as_slice(), &k1);

        let k2 = load_or_init_master_key(&key_path).expect("reload key");
        assert_eq!(k1, k2);
    }
}
