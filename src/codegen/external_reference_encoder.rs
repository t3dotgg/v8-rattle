// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/external-reference-encoder.cc, src/codegen/external-reference-encoder.h

use crate::include::v8_maybe::{Maybe, Nothing_Value, v8_Just_T_140_d378b};
use crate::src::base::bit_field::{BitField_bool_31_1, BitField_u32_0_31, base_kShift_185f4, base_kShift_b0fcb};
use crate::src::base::platform::platform::OS;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::execution::isolate::Isolate;
use crate::src::utils::address_map::{AddressToIndexHashMap, PointerToIndexHashMap};

impl ExternalReferenceEncoder {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).map_ = Isolate::external_reference_map(isolate);
        if !(*this).map_.is_null() {
            return;
        }
        let p_1 = rt::operator_new(size_of::<AddressToIndexHashMap>()) as *mut AddressToIndexHashMap;
        *p_1 = rt::zeroed!(AddressToIndexHashMap);
        AddressToIndexHashMap::ctor(p_1);
        (*this).map_ = p_1;
        Isolate::set_external_reference_map(isolate, (*this).map_);
        // Add V8's external references.
        let table = Isolate::external_reference_table(isolate);
        for i in 0..ExternalReferenceTable::kSize as u32 {
            let addr = ExternalReferenceTable::address(table, i);
            // Ignore duplicate references.
            // This can happen due to ICF. See http://crbug.com/726896.
            if PointerToIndexHashMap::<usize>::Get((*this).map_ as *const PointerToIndexHashMap<usize>, addr)
                .v8_IsNothing_const_179c1()
            {
                PointerToIndexHashMap::<usize>::Set(
                    (*this).map_ as *mut PointerToIndexHashMap<usize>,
                    addr,
                    ExternalReferenceEncoder_Value::Encode(i, false),
                );
            }
        }
        // Add external references provided by the embedder.
        let api_references = Isolate::api_external_references(isolate);
        if api_references.is_null() {
            return;
        }
        let mut i: u32 = 0;
        while *api_references.offset(i as isize) != 0 {
            let addr = *api_references.offset(i as isize) as usize;
            // Ignore duplicate references.
            // This can happen due to ICF. See http://crbug.com/726896.
            if PointerToIndexHashMap::<usize>::Get((*this).map_ as *const PointerToIndexHashMap<usize>, addr)
                .v8_IsNothing_const_179c1()
            {
                PointerToIndexHashMap::<usize>::Set(
                    (*this).map_ as *mut PointerToIndexHashMap<usize>,
                    addr,
                    ExternalReferenceEncoder_Value::Encode(i, true),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn TryEncode(this: *const Self, address: usize) -> Maybe<ExternalReferenceEncoder_Value> {
        let maybe_index =
            PointerToIndexHashMap::<usize>::Get((*this).map_ as *const PointerToIndexHashMap<usize>, address);
        if maybe_index.v8_IsNothing_const_179c1() {
            return Nothing_Value();
        }
        let result =
            ExternalReferenceEncoder_Value::new_u32(Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe_index));
        v8_Just_T_140_d378b::<ExternalReferenceEncoder_Value>(result)
    }

    pub unsafe fn Encode(this: *const Self, address: usize) -> ExternalReferenceEncoder_Value {
        let maybe_index =
            PointerToIndexHashMap::<usize>::Get((*this).map_ as *const PointerToIndexHashMap<usize>, address);
        if maybe_index.v8_IsNothing_const_179c1() {
            let addr = address as *mut rt::c_void;
            OS::PrintError(c"Unknown external reference %p.\n".as_ptr(), rt::va!(addr));
            OS::PrintError(c"%s\n".as_ptr(), rt::va!(ExternalReferenceTable::ResolveSymbol(addr)));
            OS::Abort();
        }
        let result =
            ExternalReferenceEncoder_Value::new_u32(Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe_index));
        result
    }

    pub unsafe fn NameOfAddress(this: *const Self, isolate: *mut Isolate, address: usize) -> *const i8 {
        let mut maybe_index =
            PointerToIndexHashMap::<usize>::Get((*this).map_ as *const PointerToIndexHashMap<usize>, address);
        if maybe_index.v8_IsNothing_const_179c1() {
            maybe_index = PointerToIndexHashMap::<usize>::Get(
                (*this).map_ as *const PointerToIndexHashMap<usize>,
                ExternalReference::UnwrapRedirection(address),
            );
        }
        if maybe_index.v8_IsNothing_const_179c1() {
            return c"<unknown>".as_ptr();
        }
        let value =
            ExternalReferenceEncoder_Value::new_u32(Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe_index));
        if value.is_from_api() {
            return c"<from api>".as_ptr();
        }
        ExternalReferenceTable::name(value.index())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceEncoder {
    pub map_: *mut AddressToIndexHashMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceEncoder_Value {
    pub value_: u32,
}

impl ExternalReferenceEncoder_Value {
    #[inline]
    pub unsafe fn new_u32(raw: u32) -> Self { Self { value_: raw } }

    #[inline]
    pub unsafe fn new() -> Self { Self { value_: 0 } }

    #[inline]
    pub unsafe fn Encode(index: u32, is_from_api: bool) -> u32 {
        BitField_u32_0_31::base_encode_u32_83011::<{ BitField_u32_0_31::base_kMax_03cf6 }, { base_kShift_185f4 }>(index)
            | BitField_bool_31_1::base_encode_bool_2f93b::<{ base_kShift_b0fcb }>(is_from_api)
    }

    #[inline]
    pub unsafe fn is_from_api(self) -> bool {
        BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>(self.value_)
    }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitField_u32_0_31::base_decode_u32_f0a0f::<{ BitField_u32_0_31::base_kMask_845df }, { base_kShift_185f4 }>(
            self.value_,
        )
    }
}
