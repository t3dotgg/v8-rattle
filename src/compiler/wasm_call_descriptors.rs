// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-call-descriptors.cc, src/compiler/wasm-call-descriptors.h

use crate::builtin_definitions::builtin;
use crate::lib::memory::UniquePtrZone;
use crate::src::base::flags::Flags;
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::wasm_graph_assembler::get_builtin_call_descriptor;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptors {
    pub zone: UniquePtrZone,
    pub bigint_to_i64_descriptor: *mut CallDescriptor,
    pub bigint_to_i64_descriptor_with_framestate: *mut CallDescriptor,
}

impl WasmCallDescriptors {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrZone::destroy_2::<()>(&raw mut (*this).zone); }

    #[inline]
    pub unsafe fn get_bigint_to_i64_descriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        if needs_frame_state {
            return (*this).bigint_to_i64_descriptor_with_framestate;
        }
        (*this).bigint_to_i64_descriptor
    }

    pub unsafe fn construct(this: *mut Self, allocator: *mut AccountingAllocator) {
        let p = rt::operator_new(size_of::<Zone>()) as *mut Zone;
        Zone::construct(p, allocator, c"wasm_call_descriptors".as_ptr());
        (*this).zone = UniquePtrZone::with_p(p);
        (*this).bigint_to_i64_descriptor = get_builtin_call_descriptor(
            builtin::BigIntToI64,
            (*this).zone.get(),
            StubCallMode::CallBuiltinPointer,
            false,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        (*this).bigint_to_i64_descriptor_with_framestate = get_builtin_call_descriptor(
            builtin::BigIntToI64,
            (*this).zone.get(),
            StubCallMode::CallBuiltinPointer,
            true,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
    }
}
