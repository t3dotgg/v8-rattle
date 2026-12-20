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
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadIC(&raw mut assembler);
    }

    pub unsafe fn LoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadIC_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn LoadIC_Noninlined(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadIC_Noninlined(&raw mut assembler);
    }

    pub unsafe fn LoadIC_NoFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadIC_NoFeedback(&raw mut assembler);
    }

    pub unsafe fn LoadICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICTrampoline(&raw mut assembler);
    }

    pub unsafe fn LoadICUninitializedBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICUninitializedBaseline(&raw mut assembler);
    }

    pub unsafe fn LoadICInObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            kNotSpecifiedFieldIndex,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            kNotSpecifiedFieldIndex,
        );
    }

    pub unsafe fn LoadICDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kNotSpecified,
            accessor_assembler_field_kind::kDouble,
            kNotSpecifiedFieldIndex,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            0,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            1,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            2,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            3,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField4Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            4,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField5Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            5,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField6Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            6,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField7Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kInObject,
            accessor_assembler_field_kind::kNonDouble,
            7,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            0,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            1,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            2,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICFieldBaseline(
            &raw mut assembler,
            accessor_assembler_field_location::kOutOfObject,
            accessor_assembler_field_kind::kNonDouble,
            3,
        );
    }

    pub unsafe fn LoadICConstantFromPrototypeBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICConstantFromPrototypeBaseline(&raw mut assembler);
    }

    pub unsafe fn LoadICStringLengthBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICStringLengthBaseline(&raw mut assembler);
    }

    pub unsafe fn LoadICGenericBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICGenericBaseline(&raw mut assembler);
    }

    pub unsafe fn LoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadICTrampoline_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn LoadSuperIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadSuperIC(&raw mut assembler);
    }

    pub unsafe fn LoadSuperICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadSuperICBaseline(&raw mut assembler);
    }

    pub unsafe fn KeyedLoadIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedLoadIC(&raw mut assembler);
    }

    pub unsafe fn EnumeratedKeyedLoadIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateEnumeratedKeyedLoadIC(&raw mut assembler);
    }

    pub unsafe fn EnumeratedKeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateEnumeratedKeyedLoadICBaseline(&raw mut assembler);
    }

    pub unsafe fn KeyedLoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedLoadIC_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn KeyedLoadIC_PolymorphicName(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedLoadIC_PolymorphicName(&raw mut assembler);
    }

    pub unsafe fn KeyedLoadICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedLoadICTrampoline(&raw mut assembler);
    }

    pub unsafe fn KeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedLoadICBaseline(&raw mut assembler);
    }

    pub unsafe fn KeyedLoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedLoadICTrampoline_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn LoadGlobalIC_NoFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalIC_NoFeedback(&raw mut assembler);
    }

    pub unsafe fn StoreGlobalIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreGlobalIC(&raw mut assembler);
    }

    pub unsafe fn StoreGlobalICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreGlobalICTrampoline(&raw mut assembler);
    }

    pub unsafe fn StoreGlobalICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreGlobalICBaseline(&raw mut assembler);
    }

    pub unsafe fn StoreIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreIC(&raw mut assembler);
    }

    pub unsafe fn StoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreIC_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn StoreICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreICTrampoline(&raw mut assembler);
    }

    pub unsafe fn StoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreICTrampoline_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn StoreICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreICBaseline(&raw mut assembler);
    }

    pub unsafe fn DefineNamedOwnIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineNamedOwnIC(&raw mut assembler, false);
    }

    pub unsafe fn DefineNamedOwnICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineNamedOwnICTrampoline(&raw mut assembler, false);
    }

    pub unsafe fn DefineNamedOwnICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineNamedOwnICBaseline(&raw mut assembler, false);
    }

    pub unsafe fn DefineNamedOwnInLiteralIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineNamedOwnIC(&raw mut assembler, true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineNamedOwnICTrampoline(&raw mut assembler, true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineNamedOwnICBaseline(&raw mut assembler, true);
    }

    pub unsafe fn KeyedStoreIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedStoreIC(&raw mut assembler);
    }

    pub unsafe fn KeyedStoreICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedStoreICTrampoline(&raw mut assembler);
    }

    pub unsafe fn KeyedStoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedStoreICTrampoline_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn KeyedStoreICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedStoreICBaseline(&raw mut assembler);
    }

    pub unsafe fn DefineKeyedOwnIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineKeyedOwnIC(&raw mut assembler);
    }

    pub unsafe fn DefineKeyedOwnICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineKeyedOwnICTrampoline(&raw mut assembler);
    }

    pub unsafe fn DefineKeyedOwnICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateDefineKeyedOwnICBaseline(&raw mut assembler);
    }

    pub unsafe fn StoreInArrayLiteralIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreInArrayLiteralIC(&raw mut assembler);
    }

    pub unsafe fn StoreInArrayLiteralICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateStoreInArrayLiteralICBaseline(&raw mut assembler);
    }

    pub unsafe fn CloneObjectIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateCloneObjectIC(&raw mut assembler);
    }

    pub unsafe fn CloneObjectICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateCloneObjectICBaseline(&raw mut assembler);
    }

    pub unsafe fn CloneObjectIC_Slow(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateCloneObjectIC_Slow(&raw mut assembler);
    }

    pub unsafe fn KeyedHasIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedHasIC(&raw mut assembler);
    }

    pub unsafe fn KeyedHasICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedHasICBaseline(&raw mut assembler);
    }

    pub unsafe fn KeyedHasIC_Megamorphic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedHasIC_Megamorphic(&raw mut assembler);
    }

    pub unsafe fn KeyedHasIC_PolymorphicName(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateKeyedHasIC_PolymorphicName(&raw mut assembler);
    }

    pub unsafe fn LoadGlobalIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalIC(&raw mut assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalIC(&raw mut assembler, typeof_mode::kInside);
    }

    pub unsafe fn LoadGlobalICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalICTrampoline(&raw mut assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalICTrampoline(&raw mut assembler, typeof_mode::kInside);
    }

    pub unsafe fn LoadGlobalICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalICBaseline(&raw mut assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLoadGlobalICBaseline(&raw mut assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupGlobalIC(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupGlobalIC(&raw mut assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LookupGlobalICTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupGlobalICTrampoline(&raw mut assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LookupGlobalICBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupGlobalICBaseline(&raw mut assembler, typeof_mode::kNotInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupGlobalIC(&raw mut assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupGlobalICTrampoline(&raw mut assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupGlobalICBaseline(&raw mut assembler, typeof_mode::kInside);
    }

    pub unsafe fn LookupContextNoCellTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            &raw mut assembler,
            typeof_mode::kNotInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupContextTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            &raw mut assembler,
            typeof_mode::kNotInside,
            context_mode::kHasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            &raw mut assembler,
            typeof_mode::kNotInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupScriptContextBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            &raw mut assembler,
            typeof_mode::kNotInside,
            context_mode::kHasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            &raw mut assembler,
            typeof_mode::kInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupContextInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextTrampoline(
            &raw mut assembler,
            typeof_mode::kInside,
            context_mode::kHasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            &raw mut assembler,
            typeof_mode::kInside,
            context_mode::kNoContextCells,
        );
    }

    pub unsafe fn LookupContextInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AccessorAssembler);
        AccessorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        AccessorAssembler::GenerateLookupContextBaseline(
            &raw mut assembler,
            typeof_mode::kInside,
            context_mode::kHasContextCells,
        );
    }
}
