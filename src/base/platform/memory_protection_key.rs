// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory-protection-key.cc, src/base/platform/memory-protection-key.h

use crate::imports::{
    __errno_location, address_of_pkey_alloc, address_of_pkey_free, address_of_pkey_get, address_of_pkey_mprotect,
    address_of_pkey_set, pkey_alloc, pkey_free, pkey_get, pkey_mprotect, pkey_set, pthread_attr_destroy,
    pthread_attr_getstack, pthread_getattr_np, pthread_self, sysconf,
};
use crate::include::v8_platform::{PagePermissions, page_permissions};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    CmpGTImpl_usize_usize, CmpLTImpl_i32_i32, CmpLTImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::macros::RoundUp_usize;

pub unsafe fn pkey_mprotect_plain(p0: *mut rt::c_void, p1: usize, p2: i32, p3: i32) -> i32 {
    pkey_mprotect(p0, p1, p2, p3)
}

pub unsafe fn pkey_get_plain(p0: i32) -> i32 { pkey_get(p0) }

pub unsafe fn pkey_set_plain(p0: i32, p1: u32) -> i32 { pkey_set(p0, p1) }

pub unsafe fn pkey_alloc_plain(p0: u32, p1: u32) -> i32 { pkey_alloc(p0, p1) }

pub unsafe fn pkey_free_plain(p0: i32) -> i32 { pkey_free(p0) }

pub unsafe fn GetProtectionFromMemoryPermission(permission: PagePermissions) -> i32 {
    const { assert!(page_permissions::kNoAccess == 0) };
    const { assert!(page_permissions::kRead == 1) };
    const { assert!(page_permissions::kWrite == 2) };
    const { assert!(page_permissions::kExecute == 4) };
    permission
}

/// 16 keys on x64, 8 keys on arm64.
pub const kMaxAvailableKeys: i32 = 16;

pub static g_active_keys: rt::Global<__Cr_array_b7f31<bool, 16>> = rt::Global::zeroed();

impl MemoryProtectionKey {
    /// Determine if the operating systems exposes the memory protection key APIs.
    ///
    /// This is a cheap test to see if the necessary library routines are
    /// available. It does not test whether the CPU and/or the kernel support
    /// PKEYs. For that, use the more expensive TestKeyAllocation() routine.
    pub unsafe fn HasMemoryProtectionKeyAPIs() -> bool {
        if !rt::if_defined(
            address_of_pkey_mprotect(),
            Some(pkey_mprotect_plain as unsafe fn(*mut rt::c_void, usize, i32, i32) -> i32),
        )
        .is_some()
        {
            return false;
        }
        // If {pkey_mprotect} is available, the others must also be available.
        rt::check!(
            rt::if_defined(address_of_pkey_get(), Some(pkey_get_plain as unsafe fn(i32) -> i32)).is_some()
                && rt::if_defined(address_of_pkey_set(), Some(pkey_set_plain as unsafe fn(i32, u32) -> i32)).is_some()
                && rt::if_defined(address_of_pkey_alloc(), Some(pkey_alloc_plain as unsafe fn(u32, u32) -> i32))
                    .is_some()
                && rt::if_defined(address_of_pkey_free(), Some(pkey_free_plain as unsafe fn(i32) -> i32)).is_some(),
            V8_Fatal,
            c"pkey_get && pkey_set && pkey_alloc && pkey_free"
        );
        true
    }

    /// Test whether memory protection keys can be successfully allocated on this
    /// system at runtime, implying that both the CPU and the kernel support PKEYs.
    /// This is a somewhat expensive test as it generally involves two syscalls
    /// (e.g. pkey_alloc and pkey_free on Linux).
    /// Note: as this involves allocating a PKEY, and since there's a limited
    /// number of keys, it will fail if all keys have already been allocated.
    /// Similarly, if this succeeds, it does not guarantee that a PKEY can be
    /// allocated in the future.
    pub unsafe fn TestKeyAllocation() -> bool {
        if !Self::HasMemoryProtectionKeyAPIs() {
            return false;
        }
        let key = Self::AllocateKey();
        if key == Self::kNoMemoryProtectionKey {
            return false;
        }
        Self::FreeKey(key);
        true
    }

    /// Allocates a new key. Returns kNoMemoryProtectionKey on error.
    pub unsafe fn AllocateKey() -> i32 {
        if !rt::if_defined(address_of_pkey_alloc(), Some(pkey_alloc_plain as unsafe fn(u32, u32) -> i32)).is_some() {
            return Self::kNoMemoryProtectionKey;
        }
        let key = pkey_alloc(0, Self::kNoRestrictions);
        if key != Self::kNoMemoryProtectionKey {
            let _cmp = CmpLTImpl_i32_i32(key, kMaxAvailableKeys);
            rt::check!(_cmp, V8_Fatal, c"key < kMaxAvailableKeys");
            *__Cr_array_b7f31::<bool, 16>::op_index(g_active_keys.p(), key as usize) = true;
        }
        key
    }

    /// Frees the given key which must have been obtained through AllocateKey.
    pub unsafe fn FreeKey(key: i32) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(pkey_free(key), 0);
        rt::check!(_cmp, V8_Fatal, c"pkey_free(key) == 0");
        *__Cr_array_b7f31::<bool, 16>::op_index(g_active_keys.p(), key as usize) = false;
    }

    /// Register a memory protection key that was allocated through other means.
    ///
    /// This is currently needed for SetDefaultPermissionsForAllKeysInSignalHandler
    /// to work correctly. In the future, we should obtain a
    /// MemoryProtectionKeyProvider from the embedder so that there is a single
    /// entity in the process responsible for allocating keys. Then this will no
    /// longer be needed. See also https://crbug.com/416209124.
    pub unsafe fn RegisterExternallyAllocatedKey(key: i32) {
        let _cmp = CmpLTImpl_i32_i32(key, kMaxAvailableKeys);
        rt::check!(_cmp, V8_Fatal, c"key < kMaxAvailableKeys");
        *__Cr_array_b7f31::<bool, 16>::op_index(g_active_keys.p(), key as usize) = true;
    }

    /// Associates a memory protection {key} with the given {region}.
    /// If {key} is {kNoMemoryProtectionKey} this behaves like "plain"
    /// {SetPermissions()} and associates the default key to the region. That is,
    /// explicitly calling with {kNoMemoryProtectionKey} can be used to
    /// disassociate any protection key from a region. This also means "plain"
    /// {SetPermissions()} disassociates the key from a region, making the key's
    /// access restrictions irrelevant/inactive for that region. Returns true if
    /// changing permissions and key was successful. (Returns a bool to be
    /// consistent with {SetPermissions()}). The {page_permissions} are the
    /// permissions of the page, not the key. For changing the permissions of the
    /// key, use {SetPermissionsForKey()} instead.
    pub unsafe fn SetPermissionsAndKey(region: AddressRegion, permissions: PagePermissions, key: i32) -> bool {
        rt::check!(
            !rt::if_defined(
                address_of_pkey_mprotect(),
                Some(pkey_mprotect_plain as unsafe fn(*mut rt::c_void, usize, i32, i32) -> i32)
            )
            .is_none(),
            V8_Fatal,
            c"(pkey_mprotect) != nullptr"
        );
        let address = region.begin() as *mut rt::c_void;
        let size = region.size();
        let protection = GetProtectionFromMemoryPermission(permissions);
        let success = pkey_mprotect(address, size, protection, key) == 0;
        // If `pkey_mprotect` fails for something other than ENOMEM, then the input
        // arguments were invalid.
        rt::check!(success || *__errno_location() == 12, V8_Fatal, c"success || errno == ENOMEM");
        success
    }

    /// Set the key's permissions. {key} must be valid, i.e. not
    /// {kNoMemoryProtectionKey}.
    pub unsafe fn SetPermissionsForKey(key: i32, permissions: MemoryProtectionKey_Permission) {
        // If a valid key was allocated, {pkey_set()} must also be available.
        // success
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, pkey_set(key, permissions));
        rt::check!(_cmp, V8_Fatal, c"0 == pkey_set(key, permissions)");
    }

    /// Get the permissions of the protection key {key} for the current thread.
    pub unsafe fn GetKeyPermission(key: i32) -> MemoryProtectionKey_Permission {
        // If a valid key was allocated, {pkey_get()} must also be available.
        let permission = pkey_get(key);
        rt::check!(
            permission == Self::kNoRestrictions as i32
                || permission == Self::kDisableAccess as i32
                || permission == Self::kDisableWrite as i32,
            V8_Fatal,
            c"permission == kNoRestrictions || permission == kDisableAccess || permission == kDisableWrite"
        );
        permission as MemoryProtectionKey_Permission
    }

    /// Compute the register mask for switching the permissions of the given key.
    ///
    /// The returned mask indicates which bit(s) of the memory protection key CPU
    /// register (e.g. the PKRU register on x86) must be set to set the given
    /// permissions on the given key.
    ///
    /// This is mostly useful for generating code that switches key permissions.
    pub unsafe fn ComputeRegisterMaskForPermissionSwitch(key: i32, permissions: MemoryProtectionKey_Permission) -> u32 {
        let kBitsPerKey: i32 = 2;
        (permissions as i32).wrapping_shl(key.wrapping_mul(kBitsPerKey) as u32) as u32
    }

    /// Set the default permissions for all active keys in a signal handler.
    ///
    /// Signal handlers on some platforms, for example older Linux kernels, run
    /// without access to any non-default pkey. As such, they will crash when
    /// trying to access any memory using another key. To work around that, this
    /// method should be called at the start of a signal handler to restore the
    /// default permissions for all active keys.
    ///
    /// At the moment, the default permission for a key is read-only access
    /// (kDisableWrite). If necessary in the future, we could make that
    /// configurable by passing in the default permissions into AllocateKey and
    /// remembering them alongside the key.
    pub unsafe fn SetDefaultPermissionsForAllKeysInSignalHandler(needs_full_access: bool) {
        // NOTE: This code MUST be async-signal safe

        // As a future optimization, we could compute the register state first (or
        // even let g_active_keys already resemble the final register state), and
        // then perform a single WRPKRU instruction.
        let permission: MemoryProtectionKey_Permission =
            if needs_full_access { Self::kNoRestrictions } else { Self::kDisableWrite };
        for key in 0..kMaxAvailableKeys {
            if *__Cr_array_b7f31::<bool, 16>::op_index(g_active_keys.p(), key as usize) {
                Self::SetPermissionsForKey(key, permission);
            }
        }
    }

    /// Tag the stack of the current thread with the given key.
    ///
    /// This will attempt to determine the start and size of the current thread's
    /// stack, then tag that memory with the given key. If a limit_adress is
    /// specified, only the pages up to and including that address will be tagged.
    pub unsafe fn SetKeyForCurrentThreadsStack(key: i32, limit_address: *mut rt::c_void) -> bool {
        rt::local!(attr, pthread_attr_t);
        let mut stackaddr = std::ptr::null_mut::<rt::c_void>();
        let mut stacksize: usize = 0;
        // Obtain this thread's stack bounds through the pthreads API.
        // TODO(saelo): consider generalizing this and moving it into the platform
        // API once we support other platforms here.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(pthread_getattr_np(pthread_self(), attr), 0);
        rt::check!(_cmp, V8_Fatal, c"pthread_getattr_np(pthread_self(), &attr) == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(pthread_attr_getstack(attr, &raw mut stackaddr, &raw mut stacksize), 0);
        rt::check!(_cmp, V8_Fatal, c"pthread_attr_getstack(&attr, &stackaddr, &stacksize) == 0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(pthread_attr_destroy(attr), 0);
        rt::check!(_cmp, V8_Fatal, c"pthread_attr_destroy(&attr) == 0");
        if !limit_address.is_null() {
            let start = stackaddr as usize;
            let end = start.wrapping_add(stacksize);
            let kPageSize = sysconf(_SC_PAGESIZE as i32) as usize;
            let limit = RoundUp_usize(limit_address as usize, kPageSize as isize);
            let _cmp = CmpGTImpl_usize_usize(limit, start);
            rt::check!(_cmp, V8_Fatal, c"limit > start");
            let _cmp = CmpLTImpl_usize_usize(limit, end);
            rt::check!(_cmp, V8_Fatal, c"limit < end");
            stacksize = limit.wrapping_sub(start);
        }
        let mut flags: i32 = 1 | 2;
        let mut success = pkey_mprotect(stackaddr, stacksize, flags, key) == 0;
        if !success {
            // Retry with PROT_GROWSDOWN. This is typically required for the main
            // thread's stack.
            flags |= 0x01000000;
            success = pkey_mprotect(stackaddr, stacksize, flags, key) == 0;
        }
        success
    }
}

/// ----------------------------------------------------------------------------
/// MemoryProtectionKey
///
/// This class has static methods for the different platform specific
/// functions related to memory protection key support.
///
/// TODO(416209124): Once this has stabilized further, consider moving it into a
/// MemoryProtectionKeyProvider or similar class expsed via the Platform and
/// provided by the Embedder.
/// TODO(416209124): Formalize the interaction between this class (which manages
/// memory protection keys), and VirtualAddressSpace (which manages memory,
/// potentially using a key managed by this class).
/// TODO(416209124): Consider reusing the MemoryProtectionKeyId type from
/// VirtualAddressSpace instead of raw ints. That would also give us some
/// assurance that the values are compatible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryProtectionKey {
    pub _empty: u8,
}

impl MemoryProtectionKey {
    /// Sentinel value if there is no PKU support or allocation of a key failed.
    /// This is also the return value on an error of pkey_alloc() and has the
    /// benefit that calling pkey_mprotect() with -1 behaves the same as regular
    /// mprotect().
    /// TODO(416209124): consider using an std::optional instead like we do in the
    /// VirtualAddressSpace API.
    pub const kNoMemoryProtectionKey: i32 = -1;

    /// The default ProtectionKey can be used to remove pkey assignments.
    pub const kDefaultProtectionKey: i32 = 0;
}

/// Permissions for memory protection keys on top of the page's permissions.
/// NOTE: Since there is no executable bit, the executable permission cannot be
/// withdrawn by memory protection keys.
pub type MemoryProtectionKey_Permission = u32;
impl MemoryProtectionKey {
    pub const kNoRestrictions: MemoryProtectionKey_Permission = 0;
    pub const kDisableAccess: MemoryProtectionKey_Permission = 1;
    pub const kDisableWrite: MemoryProtectionKey_Permission = 2;
}
