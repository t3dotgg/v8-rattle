// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-interceptor-map-inl.h, src/objects/js-interceptor-map.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::map::{ExtendedMap, Map};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::tagged_field::TaggedMember;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInterceptorMap {
    pub base: ExtendedMap,
    pub flags: u8,
    pub extended_padding: [u8; (TAGGED_SIZE - 2) as usize],
    pub named_interceptor: TaggedMember<InterceptorInfo>,
    pub indexed_interceptor: TaggedMember<InterceptorInfo>,
    pub fast_case_validity_cell: TaggedMember<Cell>,
}

rt::derives!(JSInterceptorMap, base: ExtendedMap);

impl JSInterceptorMap {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn named_interceptor(&self) -> Tagged<InterceptorInfo> { self.named_interceptor.load() }

    #[inline]
    pub unsafe fn set_named_interceptor(&self, interceptor_info: Tagged<InterceptorInfo>, mode: WriteBarrierMode) {
        // DCHECK(interceptor_info->is_named());
        self.named_interceptor.store(self.p().cast(), interceptor_info, mode);
    }

    #[inline]
    pub unsafe fn indexed_interceptor(&self) -> Tagged<InterceptorInfo> { self.indexed_interceptor.load() }

    #[inline]
    pub unsafe fn set_indexed_interceptor(&self, interceptor_info: Tagged<InterceptorInfo>, mode: WriteBarrierMode) {
        // DCHECK(!interceptor_info->is_named());
        self.indexed_interceptor.store(self.p().cast(), interceptor_info, mode);
    }

    #[inline]
    pub unsafe fn fast_case_validity_cell(&self) -> Tagged<Cell> { self.fast_case_validity_cell.load() }

    #[inline]
    pub unsafe fn set_fast_case_validity_cell(&self, cell: Tagged<Cell>, mode: WriteBarrierMode) {
        self.fast_case_validity_cell.store(self.p().cast(), cell, mode);
    }

    #[inline]
    pub unsafe fn supports_fast_iterable_to_list(&self) -> bool {
        BitField::<bool, 0, 1, u8>::decode::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_supports_fast_iterable_to_list(&self, value: bool) {
        self.m().flags =
            BitField::<bool, 0, 1, u8>::update::<{ BitField::<bool, 0, 1, u8>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn init_flags_and_clear_extended_padding(&self) {
        self.m().flags = 0;
        rt::memset_inline(
            self.extended_padding.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[u8; (TAGGED_SIZE - 2) as usize]>(),
        );
    }
}

impl Map {
    /// Retrieve interceptors.
    #[inline]
    pub unsafe fn get_named_interceptor(&self) -> Tagged<InterceptorInfo> {
        rt::dcheck!(self.has_named_interceptor());
        let interceptor_info =
            cast::<JSInterceptorMap, Self, _, Tagged<JSInterceptorMap>>(Tagged::from_ptr(self.p())).named_interceptor();
        // DCHECK_EQ(get_function_template_info()->get_named_property_handler(), interceptor_info);
        interceptor_info
    }

    #[inline]
    pub unsafe fn get_indexed_interceptor(&self) -> Tagged<InterceptorInfo> {
        rt::dcheck!(self.has_indexed_interceptor());
        let interceptor_info = cast::<JSInterceptorMap, Self, _, Tagged<JSInterceptorMap>>(Tagged::from_ptr(self.p()))
            .indexed_interceptor();
        // DCHECK_EQ(get_function_template_info()->get_indexed_property_handler(), interceptor_info);
        interceptor_info
    }
}
