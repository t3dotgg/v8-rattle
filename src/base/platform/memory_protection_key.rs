// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/memory-protection-key.cc, src/base/platform/memory-protection-key.h

use std::ptr;
use crate::imports::{
    __errno_location, address_of_pkey_alloc, address_of_pkey_free, address_of_pkey_get, address_of_pkey_mprotect,
    address_of_pkey_set, pkey_alloc, pkey_free, pkey_get, pkey_mprotect, pkey_set, pthread_attr_destroy,
    pthread_attr_getstack, pthread_getattr_np, pthread_self, sysconf,
};
use crate::include::v8_platform::PagePermissions;
use crate::lib::array::array;
use crate::lib::x86_64_linux_gnu::bits::confname::_SC_PAGESIZE;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_attr_t;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{check, check_eq, check_gt_3, check_lt_3, cmp_eq_impl_i32, cmp_lt_impl, v8_fatal};
use crate::src::base::macros::round_up_usize;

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

/// Permissions for memory protection keys on top of the page's permissions.
/// NOTE: Since there is no executable bit, the executable permission cannot be
/// withdrawn by memory protection keys.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryProtectionKeyPermission {
    NoRestrictions = 0,
    DisableAccess = 1,
    DisableWrite = 2,
}

impl MemoryProtectionKey {
    /// Sentinel value if there is no PKU support or allocation of a key failed.
    /// This is also the return value on an error of pkey_alloc() and has the
    /// benefit that calling pkey_mprotect() with -1 behaves the same as regular
    /// mprotect().
    /// TODO(416209124): consider using an std::optional instead like we do in the
    /// VirtualAddressSpace API.
    pub const NO_MEMORY_PROTECTION_KEY: i32 = -1;

    /// The default ProtectionKey can be used to remove pkey assignments.
    pub const DEFAULT_PROTECTION_KEY: i32 = 0;
}

impl MemoryProtectionKeyPermission {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::DisableWrite as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn pkey_mprotect_plain(p0: *mut rt::c_void, p1: usize, p2: i32, p3: i32) -> i32 {
    pkey_mprotect(p0, p1, p2, p3)
}

pub unsafe fn pkey_get_plain(p0: i32) -> i32 { pkey_get(p0) }

pub unsafe fn pkey_set_plain(p0: i32, p1: u32) -> i32 { pkey_set(p0, p1) }

pub unsafe fn pkey_alloc_plain(p0: u32, p1: u32) -> i32 { pkey_alloc(p0, p1) }

pub unsafe fn pkey_free_plain(p0: i32) -> i32 { pkey_free(p0) }

pub unsafe fn get_protection_from_memory_permission(permission: PagePermissions) -> i32 {
    const { assert!(PagePermissions::NoAccess as i32 == 0) };
    const { assert!(PagePermissions::Read as i32 == 1) };
    const { assert!(PagePermissions::Write as i32 == 2) };
    const { assert!(PagePermissions::Execute as i32 == 4) };
    permission as i32
}

/// 16 keys on x64, 8 keys on arm64.
pub const MAX_AVAILABLE_KEYS: i32 = 16;

pub static G_ACTIVE_KEYS: rt::Global<array<bool, 16>> = rt::Global::zeroed();

impl MemoryProtectionKey {
    /// Determine if the operating systems exposes the memory protection key APIs.
    ///
    /// This is a cheap test to see if the necessary library routines are
    /// available. It does not test whether the CPU and/or the kernel support
    /// PKEYs. For that, use the more expensive test_key_allocation() routine.
    pub unsafe fn has_memory_protection_key_apis() -> bool {
        if rt::if_defined(
            address_of_pkey_mprotect(),
            Some(pkey_mprotect_plain as unsafe fn(*mut rt::c_void, usize, i32, i32) -> i32),
        )
        .is_none()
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
            v8_fatal,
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
    pub unsafe fn test_key_allocation() -> bool {
        if !Self::has_memory_protection_key_apis() {
            return false;
        }
        let key = Self::allocate_key();
        if key == Self::NO_MEMORY_PROTECTION_KEY {
            return false;
        }
        Self::free_key(key);
        true
    }

    /// Allocates a new key. Returns NO_MEMORY_PROTECTION_KEY on error.
    pub unsafe fn allocate_key() -> i32 {
        if rt::if_defined(address_of_pkey_alloc(), Some(pkey_alloc_plain as unsafe fn(u32, u32) -> i32)).is_none() {
            return Self::NO_MEMORY_PROTECTION_KEY;
        }
        let key = pkey_alloc(0, MemoryProtectionKeyPermission::NoRestrictions as u32);
        if key != Self::NO_MEMORY_PROTECTION_KEY {
            let _cmp = cmp_lt_impl(key, MAX_AVAILABLE_KEYS);
            rt::check!(_cmp, v8_fatal, c"key < kMaxAvailableKeys");
            // DCHECK(!g_active_keys[key]);
            *array::<bool, 16>::index_mut(G_ACTIVE_KEYS.p(), key as usize) = true;
        }
        key
    }

    /// Frees the given key which must have been obtained through allocate_key.
    pub unsafe fn free_key(key: i32) {
        rt::dcheck!(key != Self::NO_MEMORY_PROTECTION_KEY);
        // DCHECK(g_active_keys[key]);
        check_eq!(pkey_free(key), 0, c"pkey_free(key) == 0");
        *array::<bool, 16>::index_mut(G_ACTIVE_KEYS.p(), key as usize) = false;
    }

    /// Register a memory protection key that was allocated through other means.
    ///
    /// This is currently needed for set_default_permissions_for_all_keys_in_signal_handler
    /// to work correctly. In the future, we should obtain a
    /// MemoryProtectionKeyProvider from the embedder so that there is a single
    /// entity in the process responsible for allocating keys. Then this will no
    /// longer be needed. See also https://crbug.com/416209124.
    pub unsafe fn register_externally_allocated_key(key: i32) {
        let _cmp = cmp_lt_impl(key, MAX_AVAILABLE_KEYS);
        rt::check!(_cmp, v8_fatal, c"key < kMaxAvailableKeys");
        // DCHECK(!g_active_keys[key]);
        *array::<bool, 16>::index_mut(G_ACTIVE_KEYS.p(), key as usize) = true;
    }

    /// Associates a memory protection {key} with the given {region}.
    /// If {key} is {NO_MEMORY_PROTECTION_KEY} this behaves like "plain"
    /// {set_permissions()} and associates the default key to the region. That is,
    /// explicitly calling with {NO_MEMORY_PROTECTION_KEY} can be used to
    /// disassociate any protection key from a region. This also means "plain"
    /// {set_permissions()} disassociates the key from a region, making the key's
    /// access restrictions irrelevant/inactive for that region. Returns true if
    /// changing permissions and key was successful. (Returns a bool to be
    /// consistent with {set_permissions()}). The {page_permissions} are the
    /// permissions of the page, not the key. For changing the permissions of the
    /// key, use {set_permissions_for_key()} instead.
    pub unsafe fn set_permissions_and_key(region: AddressRegion, permissions: PagePermissions, key: i32) -> bool {
        rt::dcheck!(key != Self::NO_MEMORY_PROTECTION_KEY);
        rt::check!(
            rt::if_defined(
                address_of_pkey_mprotect(),
                Some(pkey_mprotect_plain as unsafe fn(*mut rt::c_void, usize, i32, i32) -> i32)
            )
            .is_some(),
            v8_fatal,
            c"(pkey_mprotect) != nullptr"
        );
        let address = region.begin() as *mut rt::c_void;
        let size = region.size();
        let protection = get_protection_from_memory_permission(permissions);
        let success = pkey_mprotect(address, size, protection, key) == 0;
        // If `pkey_mprotect` fails for something other than ENOMEM, then the input
        // arguments were invalid.
        check!(success || *__errno_location() == 12, c"success || errno == ENOMEM");
        success
    }

    /// Set the key's permissions. {key} must be valid, i.e. not
    /// {NO_MEMORY_PROTECTION_KEY}.
    pub unsafe fn set_permissions_for_key(key: i32, permissions: MemoryProtectionKeyPermission) {
        rt::dcheck!(Self::NO_MEMORY_PROTECTION_KEY != key);
        // If a valid key was allocated, {pkey_set()} must also be available.
        rt::dcheck!(
            rt::if_defined(address_of_pkey_set(), Some(pkey_set_plain as unsafe fn(i32, u32) -> i32)).is_some()
        );
        // success
        let _cmp = cmp_eq_impl_i32(0, pkey_set(key, permissions as u32));
        rt::check!(_cmp, v8_fatal, c"0 == pkey_set(key, permissions)");
    }

    /// Get the permissions of the protection key {key} for the current thread.
    pub unsafe fn get_key_permission(key: i32) -> MemoryProtectionKeyPermission {
        rt::dcheck!(Self::NO_MEMORY_PROTECTION_KEY != key);
        // If a valid key was allocated, {pkey_get()} must also be available.
        rt::dcheck!(rt::if_defined(address_of_pkey_get(), Some(pkey_get_plain as unsafe fn(i32) -> i32)).is_some());
        let permission = pkey_get(key);
        check!(
            permission == MemoryProtectionKeyPermission::NoRestrictions as i32
                || permission == MemoryProtectionKeyPermission::DisableAccess as i32
                || permission == MemoryProtectionKeyPermission::DisableWrite as i32,
            c"permission == kNoRestrictions || permission == kDisableAccess || permission == kDisableWrite"
        );
        MemoryProtectionKeyPermission::from_raw(permission as u32)
    }

    /// Compute the register mask for switching the permissions of the given key.
    ///
    /// The returned mask indicates which bit(s) of the memory protection key CPU
    /// register (e.g. the PKRU register on x86) must be set to set the given
    /// permissions on the given key.
    ///
    /// This is mostly useful for generating code that switches key permissions.
    pub unsafe fn compute_register_mask_for_permission_switch(
        key: i32,
        permissions: MemoryProtectionKeyPermission,
    ) -> u32 {
        rt::dcheck!(!matches!(permissions, MemoryProtectionKeyPermission::NoRestrictions));
        let bits_per_key: i32 = 2;
        (permissions as i32).wrapping_shl(key.wrapping_mul(bits_per_key) as u32) as u32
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
    /// (DisableWrite). If necessary in the future, we could make that
    /// configurable by passing in the default permissions into allocate_key and
    /// remembering them alongside the key.
    pub unsafe fn set_default_permissions_for_all_keys_in_signal_handler(needs_full_access: bool) {
        // NOTE: This code MUST be async-signal safe

        // As a future optimization, we could compute the register state first (or
        // even let g_active_keys already resemble the final register state), and
        // then perform a single WRPKRU instruction.
        let permission: MemoryProtectionKeyPermission = if needs_full_access {
            MemoryProtectionKeyPermission::NoRestrictions
        } else {
            MemoryProtectionKeyPermission::DisableWrite
        };
        for key in 0..MAX_AVAILABLE_KEYS {
            if *array::<bool, 16>::index_mut(G_ACTIVE_KEYS.p(), key as usize) {
                Self::set_permissions_for_key(key, permission);
            }
        }
    }

    /// Tag the stack of the current thread with the given key.
    ///
    /// This will attempt to determine the start and size of the current thread's
    /// stack, then tag that memory with the given key. If a limit_adress is
    /// specified, only the pages up to and including that address will be tagged.
    pub unsafe fn set_key_for_current_threads_stack(key: i32, limit_address: *mut rt::c_void) -> bool {
        rt::dcheck!(Self::NO_MEMORY_PROTECTION_KEY != key);
        rt::local!(attr, pthread_attr_t);
        let mut stackaddr = ptr::null_mut::<rt::c_void>();
        let mut stacksize: usize = 0;
        // Obtain this thread's stack bounds through the pthreads API.
        // TODO(saelo): consider generalizing this and moving it into the platform
        // API once we support other platforms here.
        check_eq!(pthread_getattr_np(pthread_self(), attr), 0, c"pthread_getattr_np(pthread_self(), &attr) == 0");
        check_eq!(
            pthread_attr_getstack(attr, &raw mut stackaddr, &raw mut stacksize),
            0,
            c"pthread_attr_getstack(&attr, &stackaddr, &stacksize) == 0"
        );
        check_eq!(pthread_attr_destroy(attr), 0, c"pthread_attr_destroy(&attr) == 0");
        if !limit_address.is_null() {
            let start = stackaddr as usize;
            let end = start.wrapping_add(stacksize);
            let page_size = sysconf(_SC_PAGESIZE as i32) as usize;
            let limit = round_up_usize(limit_address as usize, page_size as isize);
            check_gt_3!(limit, start, c"limit > start");
            check_lt_3!(limit, end, c"limit < end");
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
