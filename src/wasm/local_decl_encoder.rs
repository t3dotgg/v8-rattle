// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/local-decl-encoder.cc, src/wasm/local-decl-encoder.h

use crate::lib::utility::pair;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::{HeapType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_constants::{EXACT_CODE, SHARED_FLAG_CODE};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

/// A helper for encoding local declarations prepended to the body of a function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalDeclEncoder {
    pub sig: *const FunctionSig,
    pub local_decls: ZoneVector<pair<u32, ValueType>>,
    pub total: usize,
}

impl LocalDeclEncoder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, s: *const FunctionSig) -> Self {
        Self { sig: s, local_decls: ZoneVector::<pair<u32, ValueType>>::new(zone), total: 0 }
    }

    #[inline]
    pub unsafe fn set_sig(this: *mut Self, s: *const FunctionSig) { (*this).sig = s; }

    pub unsafe fn emit(this: *const Self, buffer: *mut u8) -> usize {
        let mut pos = buffer;
        LEBHelper::write_u32v(
            &raw mut pos,
            ZoneVector::<pair<u32, ValueType>>::size(&raw const (*this).local_decls) as u32,
        );
        for local_decl in rt::each(
            ZoneVector::<pair<u32, ValueType>>::begin(&raw const (*this).local_decls),
            ZoneVector::<pair<u32, ValueType>>::end(&raw const (*this).local_decls),
        ) {
            let locals_count = (*local_decl).first;
            let locals_type = (*local_decl).second;
            LEBHelper::write_u32v(&raw mut pos, locals_count);
            *pos = ValueTypeBase::value_type_code(&raw const locals_type.base);
            pos = pos.add(1);
            if locals_type.base.encoding_needs_shared() {
                *pos = SHARED_FLAG_CODE;
                pos = pos.add(1);
            }
            if locals_type.base.encoding_needs_heap_type() {
                if locals_type.base.encoding_needs_exact() {
                    *pos = EXACT_CODE;
                    pos = pos.add(1);
                }
                LEBHelper::write_i32v(&raw mut pos, HeapType::code(&locals_type.heap_type()));
            }
        }
        rt::ptr_diff(pos, buffer) as usize
    }

    /// Add locals declarations to this helper. Return the index of the newly added
    /// local(s), with an optional adjustment for the parameters.
    pub unsafe fn add_locals(this: *mut Self, mut count: u32, type_: ValueType) -> u32 {
        let result = (*this).total.wrapping_add(if !(*this).sig.is_null() {
            FunctionSig::parameter_count((*this).sig)
        } else {
            0
        }) as u32;
        (*this).total = (*this).total.wrapping_add(count as usize);
        if !ZoneVector::<pair<u32, ValueType>>::empty(&raw const (*this).local_decls)
            && (*ZoneVector::<pair<u32, ValueType>>::back_mut(&raw mut (*this).local_decls)).second.eq(type_)
        {
            count =
                count.wrapping_add((*ZoneVector::<pair<u32, ValueType>>::back_mut(&raw mut (*this).local_decls)).first);
            ZoneVector::<pair<u32, ValueType>>::pop_back(&raw mut (*this).local_decls);
        }
        ZoneVector::<pair<u32, ValueType>>::push_back_2(
            &raw mut (*this).local_decls,
            &mut pair::<u32, ValueType>::with_u1(count, type_),
        );
        result
    }

    /// Size = (size of locals count) +
    /// (for each local pair <reps, type>, (size of reps) + (size of type))
    pub unsafe fn size(this: *const Self) -> usize {
        let mut size = LEBHelper::sizeof_u32v(ZoneVector::<pair<u32, ValueType>>::size(&raw const (*this).local_decls));
        for p in rt::values(
            ZoneVector::<pair<u32, ValueType>>::begin(&raw const (*this).local_decls),
            ZoneVector::<pair<u32, ValueType>>::end(&raw const (*this).local_decls),
        ) {
            // number of locals
            // Opcode
            size = size.wrapping_add(
                LEBHelper::sizeof_u32v(p.first as usize)
                    .wrapping_add(1)
                    .wrapping_add(if p.second.base.encoding_needs_shared() { 1i32 } else { 0i32 } as usize)
                    .wrapping_add(if p.second.base.encoding_needs_exact() { 1i32 } else { 0i32 } as usize)
                    .wrapping_add(if p.second.base.encoding_needs_heap_type() {
                        LEBHelper::sizeof_i32v(HeapType::code(&p.second.heap_type()))
                    } else {
                        0
                    }),
            );
        }
        size
    }
}
