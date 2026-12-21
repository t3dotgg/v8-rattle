// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-call-descriptors.cc, src/compiler/wasm-call-descriptors.h

use crate::builtin_definitions::builtin;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::flags::Flags;
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::wasm_graph_assembler::get_builtin_call_descriptor;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCallDescriptors {
    pub zone: unique_ptr<Zone, default_delete<Zone>>,
    pub bigint_to_i64_descriptor: Ptr<CallDescriptor>,
    pub bigint_to_i64_descriptor_with_framestate: Ptr<CallDescriptor>,
}

impl WasmCallDescriptors {
    #[inline]
    pub unsafe fn destroy(&self) { self.zone.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn get_bigint_to_i64_descriptor(&self, needs_frame_state: bool) -> Ptr<CallDescriptor> {
        if needs_frame_state {
            return self.bigint_to_i64_descriptor_with_framestate;
        }
        self.bigint_to_i64_descriptor
    }

    pub unsafe fn construct(&self, allocator: Ptr<AccountingAllocator>) {
        let p = rt::operator_new(size_of::<Zone>()).cast::<Zone>();
        p.construct(allocator, c"wasm_call_descriptors".p());
        self.m().zone = unique_ptr::<Zone, default_delete<Zone>>::with_ptr(p);
        self.m().bigint_to_i64_descriptor = get_builtin_call_descriptor(
            builtin::BigIntToI64,
            self.zone.get(),
            StubCallMode::CallBuiltinPointer,
            false,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        self.m().bigint_to_i64_descriptor_with_framestate = get_builtin_call_descriptor(
            builtin::BigIntToI64,
            self.zone.get(),
            StubCallMode::CallBuiltinPointer,
            true,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
    }
}
