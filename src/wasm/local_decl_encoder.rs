// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/local-decl-encoder.cc, src/wasm/local-decl-encoder.h

use crate::lib::utility::pair;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::leb_helper::LEBHelper;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_constants::{EXACT_CODE, SHARED_FLAG_CODE};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// A helper for encoding local declarations prepended to the body of a function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalDeclEncoder {
    pub sig: Ptr<FunctionSig>,
    pub local_decls: ZoneVector<pair<u32, ValueType>>,
    pub total: usize,
}

impl LocalDeclEncoder {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, s: Ptr<FunctionSig>) -> Self {
        Self { sig: s, local_decls: ZoneVector::new(zone), total: 0 }
    }

    #[inline]
    pub unsafe fn set_sig(&self, s: Ptr<FunctionSig>) { self.m().sig = s; }

    pub unsafe fn emit(&self, buffer: Ptr<u8>) -> usize {
        let mut pos = buffer;
        LEBHelper::write_u32v(pos.p(), self.local_decls.size() as u32);
        for local_decl in rt::each(self.local_decls.begin(), self.local_decls.end()) {
            let locals_count = local_decl.first;
            let locals_type = local_decl.second;
            LEBHelper::write_u32v(pos.p(), locals_count);
            *pos.m() = locals_type.value_type_code();
            pos = pos.add(1);
            if locals_type.encoding_needs_shared() {
                *pos.m() = SHARED_FLAG_CODE;
                pos = pos.add(1);
            }
            if locals_type.encoding_needs_heap_type() {
                if locals_type.encoding_needs_exact() {
                    *pos.m() = EXACT_CODE;
                    pos = pos.add(1);
                }
                LEBHelper::write_i32v(pos.p(), locals_type.heap_type().code());
            }
        }
        rt::dcheck!(self.size() as i128 == rt::ptr_diff(pos, buffer) as i128);
        rt::ptr_diff(pos, buffer) as usize
    }

    /// Add locals declarations to this helper. Return the index of the newly added
    /// local(s), with an optional adjustment for the parameters.
    pub unsafe fn add_locals(&self, mut count: u32, type_: ValueType) -> u32 {
        let result = self.total.wrapping_add(if !self.sig.is_null() { self.sig.parameter_count() } else { 0 }) as u32;
        self.m().total = self.total.wrapping_add(count as usize);
        if !self.local_decls.empty() && self.local_decls.back_mut().second.eq(type_) {
            count = count.wrapping_add(self.local_decls.back_mut().first);
            self.local_decls.pop_back();
        }
        self.local_decls.push_back(Ptr::to(&mut pair::with_u1(count, type_)));
        result
    }

    /// Size = (size of locals count) +
    /// (for each local pair <reps, type>, (size of reps) + (size of type))
    pub unsafe fn size(&self) -> usize {
        let mut size = LEBHelper::sizeof_u32v(self.local_decls.size());
        for p in rt::values(self.local_decls.begin(), self.local_decls.end()) {
            // number of locals
            // Opcode
            size = size.wrapping_add(
                LEBHelper::sizeof_u32v(p.first as usize)
                    .wrapping_add(1)
                    .wrapping_add(if p.second.encoding_needs_shared() { 1i32 } else { 0i32 } as usize)
                    .wrapping_add(if p.second.encoding_needs_exact() { 1i32 } else { 0i32 } as usize)
                    .wrapping_add(if p.second.encoding_needs_heap_type() {
                        LEBHelper::sizeof_i32v(p.second.heap_type().code())
                    } else {
                        0
                    }),
            );
        }
        size
    }
}
