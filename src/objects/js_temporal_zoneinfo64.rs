// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-zoneinfo64.cc, src/objects/js-temporal-zoneinfo64.h

use std::ptr;
use crate::imports::{udata_close_78, udata_get_memory_78, udata_get_raw_memory_78, udata_open_78};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::OptionalProvider;
use crate::lib::span::span;
use crate::lib::third_party::icu::source::common::udatamem::UDataMemory;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_ZERO_ERROR, u_failure};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::ResultProvider;
use rt::{Place as _, Ptr, Text as _};

/// This class wraps timezone data, either loaded from ICU4C or static data,
/// to be used with timezone-using temporal_rs APIs
///
/// Users should typically access this via
/// ZoneInfo64Provider::singleton()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneInfo64Provider {
    pub provider: unique_ptr<Provider, default_delete<Provider>>,
    pub memory: Ptr<UDataMemory>,
}

impl ZoneInfo64Provider {
    #[inline]
    pub unsafe fn provider(&self) -> Ptr<Provider> { self.provider.deref() }

    /// People should be using the singleton
    pub unsafe fn construct(&self) {
        self.m().provider = unique_ptr::<Provider, default_delete<Provider>>::new();
        let mut status = U_ZERO_ERROR;
        self.m().memory =
            Ptr::new(udata_open_78(ptr::null(), c"res".as_ptr(), c"zoneinfo64".as_ptr(), status.p().raw()));
        if u_failure(status) != 0 {
            rt::dcheck!(false);
            self.provider.assign_move_unique_ptr_move_2(Ptr::to(&mut rt::scoped(Provider::empty()).0));
            return;
        }
        // NOT udata_getLength: this ignores the header,
        // and we're parsing resb files with the header
        let mut length = self.memory.length;
        let data = Ptr::new(udata_get_raw_memory_78(self.memory.raw()));
        rt::dcheck!(!data.is_null());
        if data.is_null() {
            self.provider.assign_move_unique_ptr_move_2(Ptr::to(&mut rt::scoped(Provider::empty()).0));
            return;
        }
        // ICU4C sets length = -1 for the last entry in an offset TOC (.dat) archive
        // (e.g. when zoneinfo64.res is the final entry in a small-icu build) and for
        // all entries in a pointer TOC archive. Determine the exact byte length of
        // the ResB bundle from its self-describing index table (see res_init() in
        // ICU4C's uresdata.cpp).
        let mut resb_length: i32 = -1;
        let body = Ptr::new(udata_get_memory_78(self.memory.raw()));
        if !body.is_null() {
            let header_length: isize = rt::ptr_diff(body.cast::<u8>(), data.cast::<u8>());
            let ures_index_bundle_top: u32 = 3;
            let min_resb_bytes = ((1 + 1 + 3) * size_of::<u32>()) as isize;
            if header_length >= 0
                && header_length % 4 == 0
                && (length == -1 || length as isize >= header_length.wrapping_add(min_resb_bytes))
            {
                let body_32 = body.cast::<u32>();
                // body_32[0] is the root resource word; body_32[1..] is indexes[].
                // indexes[URES_INDEX_LENGTH] & 0xff holds the length of indexes[].
                let index_length = *body_32.add(1) & 0xff;
                if index_length > ures_index_bundle_top {
                    // indexes[URES_INDEX_BUNDLE_TOP] is the number of 32-bit words in the
                    // bundle body.
                    let bundle_top = *body_32.offset((1u32 + 3) as isize);
                    if bundle_top >= 1 + index_length && bundle_top <= 0x1000000 {
                        resb_length =
                            (header_length as i32).wrapping_add((bundle_top as usize * size_of::<u32>()) as i32);
                    }
                }
            }
        }
        rt::dcheck!(resb_length != -1);
        rt::dcheck!(!(length != -1) || resb_length <= length);
        if resb_length == -1 || (length != -1 && resb_length > length) {
            self.provider.assign_move_unique_ptr_move_2(Ptr::to(&mut rt::scoped(Provider::empty()).0));
            return;
        }
        if length == -1 {
            length = resb_length;
        }
        // This really shouldn't happen: ICU4C pads these files
        // to 4 when baking them in
        rt::dcheck!(length % 4 == 0);
        // Length may not be known. If we're not OK with that, don't proceed.
        rt::dcheck!(length != -1);
        if length % 4 != 0 || length == -1 {
            self.provider.assign_move_unique_ptr_move_2(Ptr::to(&mut rt::scoped(Provider::empty()).0));
            return;
        }
        let data_span = span::<u32>::with_first(data.cast(), (length / 4) as usize);
        rt::object!(ResultProvider, mut result = Provider::new_zoneinfo64(data_span));
        // DCHECK_WITH_MSG(result.is_ok(), "Baked-in zoneinfo64 file must parse");
        if result.is_ok() {
            rt::object!(OptionalProvider, t = result.ok());
            self.provider.assign_move_unique_ptr_move_2(t.value_move());
        } else {
            self.provider.assign_move_unique_ptr_move_2(Ptr::to(&mut rt::scoped(Provider::empty()).0));
        }
    }

    pub unsafe fn singleton() -> Ptr<Self> {
        // Allocate it so that it gets leaked (-Wno-exit-destructors)
        if SINGLETON_SINGLETON_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct();
            *SINGLETON_SINGLETON.p().m() = p;
            SINGLETON_SINGLETON_GUARD.end();
        }
        *SINGLETON_SINGLETON.p()
    }
}

/// Allocate it so that it gets leaked (-Wno-exit-destructors)
pub static SINGLETON_SINGLETON: rt::Global<Ptr<ZoneInfo64Provider>> = rt::Global::zeroed();

pub static SINGLETON_SINGLETON_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ZoneInfo64Provider {
    /// This destructor exists for completeness in case someone decides to use this
    /// as a stack value, though the default way of accessing this is via singleton.
    pub unsafe fn destroy(&self) {
        // Release provider first since it
        // may reference memory
        self.provider.assign_ptrrtcvoid_provider(Ptr::null());
        // Then clean up memory
        // This ideally is a no-op when using static data

        if !self.memory.is_null() {
            udata_close_78(self.memory.raw());
        }
        self.provider.destroy_3();
    }
}
