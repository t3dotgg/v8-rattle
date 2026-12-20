// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-ic-gen.cc

use crate::src::builtins::builtins::Generate;
use crate::src::common::globals::{context_mode, typeof_mode};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::ic::accessor_assembler::{
    AccessorAssembler, accessor_assembler_field_kind, accessor_assembler_field_location,
};

pub const kNotSpecifiedFieldIndex: i32 = AccessorAssembler::kNotSpecifiedFieldIndex;

impl Generate {
    pub unsafe fn LoadIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadIC(assembler);
    }

    pub unsafe fn LoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadIC_Megamorphic(assembler);
    }

    pub unsafe fn LoadIC_Noninlined(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadIC_Noninlined(assembler);
    }

    pub unsafe fn LoadIC_NoFeedback(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadIC_NoFeedback(assembler);
    }

    pub unsafe fn LoadICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICTrampoline(assembler);
    }

    pub unsafe fn LoadICUninitializedBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICUninitializedBaseline(assembler);
    }

    pub unsafe fn LoadICInObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            kNotSpecifiedFieldIndex,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            kNotSpecifiedFieldIndex,
        );
    }

    pub unsafe fn LoadICDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kNotSpecified,
            accessor_assembler_field_kind::kDouble,
            kNotSpecifiedFieldIndex,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            0,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            1,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            2,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            3,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField4Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            4,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField5Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            5,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField6Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            6,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField7Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            7,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            0,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            1,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            2,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            3,
        );
    }

    pub unsafe fn LoadICConstantFromPrototypeBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICConstantFromPrototypeBaseline(assembler);
    }

    pub unsafe fn LoadICStringLengthBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICStringLengthBaseline(assembler);
    }

    pub unsafe fn LoadICGenericBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICGenericBaseline(assembler);
    }

    pub unsafe fn LoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadICTrampoline_Megamorphic(assembler);
    }

    pub unsafe fn LoadSuperIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadSuperIC(assembler);
    }

    pub unsafe fn LoadSuperICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadSuperICBaseline(assembler);
    }

    pub unsafe fn KeyedLoadIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedLoadIC(assembler);
    }

    pub unsafe fn EnumeratedKeyedLoadIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateEnumeratedKeyedLoadIC(assembler);
    }

    pub unsafe fn EnumeratedKeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateEnumeratedKeyedLoadICBaseline(assembler);
    }

    pub unsafe fn KeyedLoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedLoadIC_Megamorphic(assembler);
    }

    pub unsafe fn KeyedLoadIC_PolymorphicName(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedLoadIC_PolymorphicName(assembler);
    }

    pub unsafe fn KeyedLoadICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedLoadICTrampoline(assembler);
    }

    pub unsafe fn KeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedLoadICBaseline(assembler);
    }

    pub unsafe fn KeyedLoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedLoadICTrampoline_Megamorphic(assembler);
    }

    pub unsafe fn LoadGlobalIC_NoFeedback(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalIC_NoFeedback(assembler);
    }

    pub unsafe fn StoreGlobalIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreGlobalIC(assembler);
    }

    pub unsafe fn StoreGlobalICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreGlobalICTrampoline(assembler);
    }

    pub unsafe fn StoreGlobalICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreGlobalICBaseline(assembler);
    }

    pub unsafe fn StoreIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreIC(assembler);
    }

    pub unsafe fn StoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreIC_Megamorphic(assembler);
    }

    pub unsafe fn StoreICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreICTrampoline(assembler);
    }

    pub unsafe fn StoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreICTrampoline_Megamorphic(assembler);
    }

    pub unsafe fn StoreICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreICBaseline(assembler);
    }

    pub unsafe fn DefineNamedOwnIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineNamedOwnIC(assembler, false);
    }

    pub unsafe fn DefineNamedOwnICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineNamedOwnICTrampoline(assembler, false);
    }

    pub unsafe fn DefineNamedOwnICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineNamedOwnICBaseline(assembler, false);
    }

    pub unsafe fn DefineNamedOwnInLiteralIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineNamedOwnIC(assembler, true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineNamedOwnICTrampoline(assembler, true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineNamedOwnICBaseline(assembler, true);
    }

    pub unsafe fn KeyedStoreIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedStoreIC(assembler);
    }

    pub unsafe fn KeyedStoreICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedStoreICTrampoline(assembler);
    }

    pub unsafe fn KeyedStoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedStoreICTrampoline_Megamorphic(assembler);
    }

    pub unsafe fn KeyedStoreICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedStoreICBaseline(assembler);
    }

    pub unsafe fn DefineKeyedOwnIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineKeyedOwnIC(assembler);
    }

    pub unsafe fn DefineKeyedOwnICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineKeyedOwnICTrampoline(assembler);
    }

    pub unsafe fn DefineKeyedOwnICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateDefineKeyedOwnICBaseline(assembler);
    }

    pub unsafe fn StoreInArrayLiteralIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreInArrayLiteralIC(assembler);
    }

    pub unsafe fn StoreInArrayLiteralICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateStoreInArrayLiteralICBaseline(assembler);
    }

    pub unsafe fn CloneObjectIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateCloneObjectIC(assembler);
    }

    pub unsafe fn CloneObjectICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateCloneObjectICBaseline(assembler);
    }

    pub unsafe fn CloneObjectIC_Slow(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateCloneObjectIC_Slow(assembler);
    }

    pub unsafe fn KeyedHasIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedHasIC(assembler);
    }

    pub unsafe fn KeyedHasICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedHasICBaseline(assembler);
    }

    pub unsafe fn KeyedHasIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedHasIC_Megamorphic(assembler);
    }

    pub unsafe fn KeyedHasIC_PolymorphicName(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateKeyedHasIC_PolymorphicName(assembler);
    }

    pub unsafe fn LoadGlobalIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalIC(assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalIC(assembler, typeof_mode::kInside);
    }

    pub unsafe fn LoadGlobalICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalICTrampoline(assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalICTrampoline(assembler, typeof_mode::kInside);
    }

    pub unsafe fn LoadGlobalICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalICBaseline(assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLoadGlobalICBaseline(assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupGlobalIC(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupGlobalIC(assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LookupGlobalICTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupGlobalICTrampoline(assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LookupGlobalICBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupGlobalICBaseline(assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupGlobalIC(assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupGlobalICTrampoline(assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupGlobalICBaseline(assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupContextNoCellTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            assembler,
            typeof_mode::kNotInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupContextTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            assembler,
            typeof_mode::kNotInside,
            context_mode::kHasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            assembler,
            typeof_mode::kNotInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupScriptContextBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            assembler,
            typeof_mode::kNotInside,
            context_mode::kHasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            assembler,
            typeof_mode::kInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupContextInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            assembler,
            typeof_mode::kInside,
            context_mode::kHasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            assembler,
            typeof_mode::kInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupContextInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AccessorAssembler);
        AccessorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            assembler,
            typeof_mode::kInside,
            context_mode::kHasContextCells,
        );
    }
}
