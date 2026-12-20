// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-interceptor-map-inl.h, src/objects/js-interceptor-map.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::BitField_bool_0_1_u8;
use crate::src::objects::casting::Cast_JSInterceptorMap_Map_Tagged;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::{ExtendedMap, Map};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_Cell, Tagged_InterceptorInfo, Tagged_Map};
use crate::src::objects::tagged_field::{TaggedMember_Cell, TaggedMember_InterceptorInfo};

impl JSInterceptorMap {
    #[inline]
    pub unsafe fn named_interceptor(this: *const Self) -> Tagged_InterceptorInfo { (*this).named_interceptor_.load() }

    #[inline]
    pub unsafe fn set_named_interceptor(
        this: *mut Self,
        interceptor_info: Tagged_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_InterceptorInfo::store(
            &raw mut (*this).named_interceptor_,
            this as *mut HeapObject,
            interceptor_info,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_interceptor(this: *const Self) -> Tagged_InterceptorInfo {
        (*this).indexed_interceptor_.load()
    }

    #[inline]
    pub unsafe fn set_indexed_interceptor(
        this: *mut Self,
        interceptor_info: Tagged_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_InterceptorInfo::store(
            &raw mut (*this).indexed_interceptor_,
            this as *mut HeapObject,
            interceptor_info,
            mode,
        );
    }

    #[inline]
    pub unsafe fn fast_case_validity_cell(this: *const Self) -> Tagged_Cell { (*this).fast_case_validity_cell_.load() }

    #[inline]
    pub unsafe fn set_fast_case_validity_cell(this: *mut Self, cell: Tagged_Cell, mode: WriteBarrierMode) {
        TaggedMember_Cell::store(&raw mut (*this).fast_case_validity_cell_, this as *mut HeapObject, cell, mode);
    }

    #[inline]
    pub unsafe fn supports_fast_iterable_to_list(this: *const Self) -> bool {
        BitField_bool_0_1_u8::decode((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_supports_fast_iterable_to_list(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_0_1_u8::update((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn init_flags_and_clear_extended_padding(this: *mut Self) {
        (*this).flags_ = 0;
        rt::memset_inline(&raw mut (*this).extended_padding_ as *mut rt::c_void, 0i32, size_of::<[u8; 2]>());
    }
}

impl Map {
    #[inline]
    pub unsafe fn GetNamedInterceptor(this: *const Self) -> Tagged_InterceptorInfo {
        let interceptor_info = JSInterceptorMap::named_interceptor(
            Cast_JSInterceptorMap_Map_Tagged(Tagged_Map::new_Map_ptr(this), SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        interceptor_info
    }

    #[inline]
    pub unsafe fn GetIndexedInterceptor(this: *const Self) -> Tagged_InterceptorInfo {
        let interceptor_info = JSInterceptorMap::indexed_interceptor(
            Cast_JSInterceptorMap_Map_Tagged(Tagged_Map::new_Map_ptr(this), SourceLocation::CurrentIfDebug())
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
    pub extended_padding_: [u8; 2],
    pub named_interceptor_: TaggedMember_InterceptorInfo,
    pub indexed_interceptor_: TaggedMember_InterceptorInfo,
    pub fast_case_validity_cell_: TaggedMember_Cell,
}
