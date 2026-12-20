// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-interceptor-map-inl.h, src/objects/js-interceptor-map.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, base_kShift_185f4};
use crate::src::common::globals::kTaggedSize;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::cell::Cell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::{ExtendedMap, Map};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember_Cell, TaggedMember_InterceptorInfo};

impl JSInterceptorMap {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn named_interceptor(this: *const Self) -> internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject> {
        (*this).named_interceptor_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_named_interceptor(
        this: *mut Self,
        interceptor_info: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_InterceptorInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).named_interceptor_,
            this as *mut HeapObject,
            interceptor_info,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_interceptor(this: *const Self) -> internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject> {
        (*this).indexed_interceptor_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_indexed_interceptor(
        this: *mut Self,
        interceptor_info: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_InterceptorInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).indexed_interceptor_,
            this as *mut HeapObject,
            interceptor_info,
            mode,
        );
    }

    #[inline]
    pub unsafe fn fast_case_validity_cell(this: *const Self) -> internal_Tagged_c3d49<Cell, Tagged_HeapObject> {
        (*this).fast_case_validity_cell_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_fast_case_validity_cell(
        this: *mut Self,
        cell: internal_Tagged_c3d49<Cell, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Cell::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).fast_case_validity_cell_,
            this as *mut HeapObject,
            cell,
            mode,
        );
    }

    #[inline]
    pub unsafe fn supports_fast_iterable_to_list(this: *const Self) -> bool {
        BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_b9260 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_supports_fast_iterable_to_list(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_0_1_u8::update_bool::<
            { BitField_bool_0_1_u8::base_kMask_b9260 },
            { base_kShift_185f4 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn init_flags_and_clear_extended_padding(this: *mut Self) {
        (*this).flags_ = 0;
        rt::memset_inline(
            &raw mut (*this).extended_padding_ as *mut rt::c_void,
            0i32,
            size_of::<[u8; (kTaggedSize - 2) as usize]>(),
        );
    }
}

impl Map {
    /// Retrieve interceptors.
    #[inline]
    pub unsafe fn GetNamedInterceptor(this: *const Self) -> internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject> {
        let interceptor_info = JSInterceptorMap::named_interceptor(
            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSInterceptorMap>(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        interceptor_info
    }

    #[inline]
    pub unsafe fn GetIndexedInterceptor(
        this: *const Self,
    ) -> internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject> {
        let interceptor_info = JSInterceptorMap::indexed_interceptor(
            internal_Cast_T_SourceLocation_520_d1ea1::<Self, JSInterceptorMap>(
                internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new_T(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        );
        interceptor_info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSInterceptorMap {
    pub base: ExtendedMap,
    pub flags_: u8,
    pub extended_padding_: [u8; (kTaggedSize - 2) as usize],
    pub named_interceptor_: TaggedMember_InterceptorInfo,
    pub indexed_interceptor_: TaggedMember_InterceptorInfo,
    pub fast_case_validity_cell_: TaggedMember_Cell,
}
