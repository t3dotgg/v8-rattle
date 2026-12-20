// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-call-descriptors.cc, src/compiler/wasm-call-descriptors.h

use crate::builtin_definitions::builtin;
use crate::src::common::globals::stub_call_mode;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::wasm_graph_assembler::GetBuiltinCallDescriptor;
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Zone;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

impl WasmCallDescriptors {
    pub unsafe fn ctor(this: *mut Self, allocator: *mut AccountingAllocator) {
        let p_1 = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::ctor(p_1, allocator, c"wasm_call_descriptors".as_ptr());
        (*this).zone_ = unique_ptr_Zone::new_default_delete_Zone_0_Zone_ptr(p_1);
        (*this).bigint_to_i64_descriptor_ = GetBuiltinCallDescriptor(
            builtin::BigIntToI64,
            (*this).zone_.get(),
            stub_call_mode::kCallBuiltinPointer,
            false,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
        );
        (*this).bigint_to_i64_descriptor_with_framestate_ = GetBuiltinCallDescriptor(
            builtin::BigIntToI64,
            (*this).zone_.get(),
            stub_call_mode::kCallBuiltinPointer,
            true,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptors {
    pub zone_: unique_ptr_Zone,
    pub bigint_to_i64_descriptor_: *mut CallDescriptor,
    pub bigint_to_i64_descriptor_with_framestate_: *mut CallDescriptor,
}

impl WasmCallDescriptors {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Zone::dtor(&raw mut (*this).zone_); }

    #[inline]
    pub unsafe fn GetBigIntToI64Descriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        if needs_frame_state {
            return (*this).bigint_to_i64_descriptor_with_framestate_;
        }
        (*this).bigint_to_i64_descriptor_
    }
}
