//! Windows ACL for `secrets.env` and the backups folder: a protected DACL with a single
//! entry for the current user.
//!
//! Done through the Win32 API instead of `icacls`: `icacls /grant:r` keeps explicit
//! entries for other principals, and reading its output means parsing localized names.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HANDLE, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    GetNamedSecurityInfoW, SE_FILE_OBJECT, SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_FLAGS, ACE_HEADER, ACL, ACL_REVISION, AddAccessAllowedAceEx,
    CONTAINER_INHERIT_ACE, DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetLengthSid,
    GetSecurityDescriptorControl, GetTokenInformation, InitializeAcl, OBJECT_INHERIT_ACE,
    PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED, TOKEN_QUERY,
    TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::FILE_ALL_ACCESS;
use windows_sys::Win32::System::SystemServices::{ACCESS_ALLOWED_ACE_TYPE, ACCESS_DENIED_ACE_TYPE};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Replaces the file DACL with full access for the current user only, no inheritance.
pub fn restrict(path: &Path) -> anyhow::Result<()> {
    owner_only(path, 0)
}

/// Same as [`restrict`] for a folder; files and folders created inside inherit it.
pub fn restrict_dir(path: &Path) -> anyhow::Result<()> {
    owner_only(path, OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE)
}

fn owner_only(path: &Path, flags: ACE_FLAGS) -> anyhow::Result<()> {
    let user = token_user()?;
    // SAFETY: `user` comes from `token_user`, so it holds a TOKEN_USER.
    let sid = unsafe { user_sid(&user) };
    // SAFETY: `sid` points into `user`, which outlives the block. `acl_buf` is zeroed, 8-byte
    // aligned and at least `acl_len` bytes long, room for the header, one ACE and the SID. `wide` is
    // NUL-terminated and outlives SetNamedSecurityInfoW, which copies the ACL.
    unsafe {
        let sid_len = GetLengthSid(sid) as usize;
        let acl_len = size_of::<ACL>() + size_of::<ACCESS_ALLOWED_ACE>() + sid_len;
        let mut acl_buf = vec![0u64; acl_len.div_ceil(8)];
        let acl = acl_buf.as_mut_ptr() as *mut ACL;
        if InitializeAcl(acl, acl_len as u32, ACL_REVISION) == 0 {
            anyhow::bail!("InitializeAcl: {}", std::io::Error::last_os_error());
        }
        if AddAccessAllowedAceEx(acl, ACL_REVISION, flags, FILE_ALL_ACCESS, sid) == 0 {
            anyhow::bail!("AddAccessAllowedAceEx: {}", std::io::Error::last_os_error());
        }
        let wide = wide(path);
        let info = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
        let code = SetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            info,
            null_mut(),
            null_mut(),
            acl,
            null(),
        );
        if code != ERROR_SUCCESS {
            anyhow::bail!(
                "restringir ACL de {}: {}",
                path.display(),
                std::io::Error::from_raw_os_error(code as i32)
            );
        }
    }
    Ok(())
}

/// True if the DACL is protected and every allow entry is for the current user.
pub fn is_private(path: &Path) -> anyhow::Result<bool> {
    read_dacl(path, true)
}

/// True if every allow entry is for the current user, inherited or not.
#[cfg(test)]
pub fn only_user(path: &Path) -> anyhow::Result<bool> {
    read_dacl(path, false)
}

fn read_dacl(path: &Path, must_be_protected: bool) -> anyhow::Result<bool> {
    let user = token_user()?;
    // SAFETY: `user` comes from `token_user`, so it holds a TOKEN_USER.
    let sid = unsafe { user_sid(&user) };
    // SAFETY: `wide` is NUL-terminated and the out pointers are locals. On success `dacl` is null
    // (checked by `!dacl.is_null()` before use) or points into `sd`, which stays allocated until
    // the LocalFree below, after the last use of `dacl`; `sid` points into `user`.
    unsafe {
        let wide = wide(path);
        let mut dacl: *mut ACL = null_mut();
        let mut sd: PSECURITY_DESCRIPTOR = null_mut();
        let code = GetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            null_mut(),
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        );
        if code != ERROR_SUCCESS {
            anyhow::bail!(
                "ler ACL de {}: {}",
                path.display(),
                std::io::Error::from_raw_os_error(code as i32)
            );
        }
        let protection_ok = !must_be_protected || protected(sd);
        let private = !dacl.is_null() && protection_ok && only_user_allowed(dacl, sid);
        LocalFree(sd);
        Ok(private)
    }
}

/// # Safety
/// `sd` must be a valid security descriptor, such as GetNamedSecurityInfoW returns.
unsafe fn protected(sd: PSECURITY_DESCRIPTOR) -> bool {
    let mut control = 0u16;
    let mut revision = 0u32;
    // SAFETY: `sd` is valid by the contract of this function; the out pointers are locals.
    let ok = unsafe { GetSecurityDescriptorControl(sd, &mut control, &mut revision) };
    ok != 0 && control & SE_DACL_PROTECTED != 0
}

/// # Safety
/// `dacl` must point to a valid ACL and `sid` to a valid SID, both alive for the whole call.
unsafe fn only_user_allowed(dacl: *mut ACL, sid: *mut c_void) -> bool {
    // SAFETY: `dacl` is a valid ACL by the contract of this function.
    let count = unsafe { (*dacl).AceCount };
    for index in 0..count as u32 {
        let mut ace: *mut c_void = null_mut();
        // SAFETY: `dacl` is valid, `index` is below AceCount and `ace` is a valid out pointer.
        if unsafe { GetAce(dacl, index, &mut ace) } == 0 {
            return false;
        }
        // SAFETY: GetAce succeeded, so `ace` points to an ACE, which starts with an ACE_HEADER.
        let kind = unsafe { (*(ace as *const ACE_HEADER)).AceType } as u32;
        if kind == ACCESS_DENIED_ACE_TYPE {
            continue;
        }
        if kind != ACCESS_ALLOWED_ACE_TYPE {
            return false;
        }
        // SAFETY: the type is ACCESS_ALLOWED_ACE_TYPE, so `ace` is an ACCESS_ALLOWED_ACE; only the
        // address of its SID field is taken.
        let ace_sid = unsafe { &raw const (*(ace as *const ACCESS_ALLOWED_ACE)).SidStart };
        // SAFETY: both pointers are valid SIDs; the ACE SID lives as long as `dacl`.
        if unsafe { EqualSid(ace_sid as *mut c_void, sid) } == 0 {
            return false;
        }
    }
    true
}

/// `TOKEN_USER` of the current process, in an 8-byte aligned buffer.
fn token_user() -> anyhow::Result<Vec<u64>> {
    // SAFETY: `token` is the handle OpenProcessToken filled in, closed once. The first
    // GetTokenInformation call only asks for the length; `buf` is zeroed, 8-byte aligned and
    // at least `len` bytes long.
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            anyhow::bail!("OpenProcessToken: {}", std::io::Error::last_os_error());
        }
        let mut len = 0u32;
        GetTokenInformation(token, TokenUser, null_mut(), 0, &mut len);
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            buf.as_mut_ptr() as *mut c_void,
            len,
            &mut len,
        );
        CloseHandle(token);
        if ok == 0 {
            anyhow::bail!("GetTokenInformation: {}", std::io::Error::last_os_error());
        }
        Ok(buf)
    }
}

/// # Safety
/// `token_user` must be what `token_user()` returns: a TOKEN_USER in an 8-byte aligned buffer.
/// The returned SID points into that buffer and is valid only while it lives.
unsafe fn user_sid(token_user: &[u64]) -> *mut c_void {
    // SAFETY: by the contract of this function `token_user` holds a TOKEN_USER, so the cast and
    // the read are valid; the SID points into the same buffer.
    unsafe { (*(token_user.as_ptr() as *const TOKEN_USER)).User.Sid }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}
