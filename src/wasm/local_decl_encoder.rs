// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/local-decl-encoder.cc, src/wasm/local-decl-encoder.h

use crate::lib::__utility::pair::pair;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::{HeapType, ValueType, ValueTypeBase};
use crate::src::wasm::wasm_constants::{kExactCode, kSharedFlagCode};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_pair_u32_ValueType;

impl LocalDeclEncoder {
    pub unsafe fn Emit(this: *const Self, buffer: *mut u8) -> usize {
        let mut pos = buffer;
        LEBHelper::write_u32v(
            &raw mut pos,
            ZoneVector_pair_u32_ValueType::size(&raw const (*this).local_decls_) as u32,
        );
        for local_decl in rt::each(
            ZoneVector_pair_u32_ValueType::begin_const(&raw const (*this).local_decls_),
            ZoneVector_pair_u32_ValueType::end_const(&raw const (*this).local_decls_),
        ) {
            let locals_count = (*local_decl).first;
            let locals_type = (*local_decl).second;
            LEBHelper::write_u32v(&raw mut pos, locals_count);
            *pos = ValueTypeBase::value_type_code(&raw const locals_type.base);
            pos = pos.add(1);
            if locals_type.base.encoding_needs_shared() {
                *pos = kSharedFlagCode;
                pos = pos.add(1);
            }
            if locals_type.base.encoding_needs_heap_type() {
                if locals_type.base.encoding_needs_exact() {
                    *pos = kExactCode;
                    pos = pos.add(1);
                }
                LEBHelper::write_i32v(&raw mut pos, HeapType::code(&locals_type.heap_type()));
            }
        }
        rt::ptr_diff(pos, buffer) as usize
    }

    /// Add locals declarations to this helper. Return the index of the newly added
    /// local(s), with an optional adjustment for the parameters.
    pub unsafe fn AddLocals(this: *mut Self, mut count: u32, type_: ValueType) -> u32 {
        let result = (*this).total_.wrapping_add(if !(*this).sig_.is_null() {
            Signature::<ValueType>::parameter_count((*this).sig_)
        } else {
            0
        }) as u32;
        (*this).total_ = (*this).total_.wrapping_add(count as usize);
        if !ZoneVector_pair_u32_ValueType::empty(&raw const (*this).local_decls_)
            && (*ZoneVector_pair_u32_ValueType::back(&raw mut (*this).local_decls_)).second.op_eq(type_)
        {
            count = count.wrapping_add((*ZoneVector_pair_u32_ValueType::back(&raw mut (*this).local_decls_)).first);
            ZoneVector_pair_u32_ValueType::internal_pop_back_25ff7(&raw mut (*this).local_decls_);
        }
        ZoneVector_pair_u32_ValueType::internal_push_back_T_687cb(
            &raw mut (*this).local_decls_,
            &mut pair::<u32, ValueType>::__Cr_new_T_T_155_a811d(count, type_),
        );
        result
    }

    /// Size = (size of locals count) +
    /// (for each local pair <reps, type>, (size of reps) + (size of type))
    pub unsafe fn Size(this: *const Self) -> usize {
        let mut size = LEBHelper::sizeof_u32v(ZoneVector_pair_u32_ValueType::size(&raw const (*this).local_decls_));
        for p in rt::values(
            ZoneVector_pair_u32_ValueType::begin_const(&raw const (*this).local_decls_),
            ZoneVector_pair_u32_ValueType::end_const(&raw const (*this).local_decls_),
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

/// A helper for encoding local declarations prepended to the body of a function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalDeclEncoder {
    pub sig_: *const Signature<ValueType>,
    pub local_decls_: ZoneVector_pair_u32_ValueType,
    pub total_: usize,
}

impl LocalDeclEncoder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, s: *const Signature<ValueType>) -> Self {
        Self { sig_: s, local_decls_: ZoneVector_pair_u32_ValueType::new(zone), total_: 0 }
    }

    #[inline]
    pub unsafe fn set_sig(this: *mut Self, s: *const Signature<ValueType>) { (*this).sig_ = s; }
}
