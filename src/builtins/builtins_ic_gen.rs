// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-ic-gen.cc

use crate::src::builtins::builtins::Generate;
use crate::src::common::globals::{ContextMode, TypeofMode};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::ic::accessor_assembler::{AccessorAssembler, FieldKind, FieldLocation};

pub const NOT_SPECIFIED_FIELD_INDEX: i32 = AccessorAssembler::NOT_SPECIFIED_FIELD_INDEX;

impl Generate {
    pub unsafe fn LoadIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic(assembler);
    }

    pub unsafe fn LoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_megamorphic(assembler);
    }

    pub unsafe fn LoadIC_Noninlined(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_noninlined(assembler);
    }

    pub unsafe fn LoadIC_NoFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_no_feedback(assembler);
    }

    pub unsafe fn LoadICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_trampoline(assembler);
    }

    pub unsafe fn LoadICUninitializedBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_uninitialized_baseline(assembler);
    }

    pub unsafe fn LoadICInObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::InObject,
            FieldKind::NonDouble,
            NOT_SPECIFIED_FIELD_INDEX,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::OutOfObject,
            FieldKind::NonDouble,
            NOT_SPECIFIED_FIELD_INDEX,
        );
    }

    pub unsafe fn LoadICDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::NotSpecified,
            FieldKind::Double,
            NOT_SPECIFIED_FIELD_INDEX,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 0);
    }

    pub unsafe fn LoadICInObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 1);
    }

    pub unsafe fn LoadICInObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 2);
    }

    pub unsafe fn LoadICInObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 3);
    }

    pub unsafe fn LoadICInObjectNonDoubleField4Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 4);
    }

    pub unsafe fn LoadICInObjectNonDoubleField5Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 5);
    }

    pub unsafe fn LoadICInObjectNonDoubleField6Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 6);
    }

    pub unsafe fn LoadICInObjectNonDoubleField7Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(assembler, FieldLocation::InObject, FieldKind::NonDouble, 7);
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::OutOfObject,
            FieldKind::NonDouble,
            0,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::OutOfObject,
            FieldKind::NonDouble,
            1,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::OutOfObject,
            FieldKind::NonDouble,
            2,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_field_baseline(
            assembler,
            FieldLocation::OutOfObject,
            FieldKind::NonDouble,
            3,
        );
    }

    pub unsafe fn LoadICConstantFromPrototypeBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_constant_from_prototype_baseline(assembler);
    }

    pub unsafe fn LoadICStringLengthBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_string_length_baseline(assembler);
    }

    pub unsafe fn LoadICGenericBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_generic_baseline(assembler);
    }

    pub unsafe fn LoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_ic_trampoline_megamorphic(assembler);
    }

    pub unsafe fn LoadSuperIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_super_ic(assembler);
    }

    pub unsafe fn LoadSuperICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_super_ic_baseline(assembler);
    }

    pub unsafe fn KeyedLoadIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_load_ic(assembler);
    }

    pub unsafe fn EnumeratedKeyedLoadIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_enumerated_keyed_load_ic(assembler);
    }

    pub unsafe fn EnumeratedKeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_enumerated_keyed_load_ic_baseline(assembler);
    }

    pub unsafe fn KeyedLoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_load_ic_megamorphic(assembler);
    }

    pub unsafe fn KeyedLoadIC_PolymorphicName(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_load_ic_polymorphic_name(assembler);
    }

    pub unsafe fn KeyedLoadICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_load_ic_trampoline(assembler);
    }

    pub unsafe fn KeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_load_ic_baseline(assembler);
    }

    pub unsafe fn KeyedLoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_load_ic_trampoline_megamorphic(assembler);
    }

    pub unsafe fn LoadGlobalIC_NoFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic_no_feedback(assembler);
    }

    pub unsafe fn StoreGlobalIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_global_ic(assembler);
    }

    pub unsafe fn StoreGlobalICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_global_ic_trampoline(assembler);
    }

    pub unsafe fn StoreGlobalICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_global_ic_baseline(assembler);
    }

    pub unsafe fn StoreIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_ic(assembler);
    }

    pub unsafe fn StoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_ic_megamorphic(assembler);
    }

    pub unsafe fn StoreICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_ic_trampoline(assembler);
    }

    pub unsafe fn StoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_ic_trampoline_megamorphic(assembler);
    }

    pub unsafe fn StoreICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_ic_baseline(assembler);
    }

    pub unsafe fn DefineNamedOwnIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_named_own_ic(assembler, false);
    }

    pub unsafe fn DefineNamedOwnICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_named_own_ic_trampoline(assembler, false);
    }

    pub unsafe fn DefineNamedOwnICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_named_own_ic_baseline(assembler, false);
    }

    pub unsafe fn DefineNamedOwnInLiteralIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_named_own_ic(assembler, true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_named_own_ic_trampoline(assembler, true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_named_own_ic_baseline(assembler, true);
    }

    pub unsafe fn KeyedStoreIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_store_ic(assembler);
    }

    pub unsafe fn KeyedStoreICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_store_ic_trampoline(assembler);
    }

    pub unsafe fn KeyedStoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_store_ic_trampoline_megamorphic(assembler);
    }

    pub unsafe fn KeyedStoreICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_store_ic_baseline(assembler);
    }

    pub unsafe fn DefineKeyedOwnIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_keyed_own_ic(assembler);
    }

    pub unsafe fn DefineKeyedOwnICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_keyed_own_ic_trampoline(assembler);
    }

    pub unsafe fn DefineKeyedOwnICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_define_keyed_own_ic_baseline(assembler);
    }

    pub unsafe fn StoreInArrayLiteralIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_in_array_literal_ic(assembler);
    }

    pub unsafe fn StoreInArrayLiteralICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_store_in_array_literal_ic_baseline(assembler);
    }

    pub unsafe fn CloneObjectIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_clone_object_ic(assembler);
    }

    pub unsafe fn CloneObjectICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_clone_object_ic_baseline(assembler);
    }

    pub unsafe fn CloneObjectIC_Slow(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_clone_object_ic_slow(assembler);
    }

    pub unsafe fn KeyedHasIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_has_ic(assembler);
    }

    pub unsafe fn KeyedHasICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_has_ic_baseline(assembler);
    }

    pub unsafe fn KeyedHasIC_Megamorphic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_has_ic_megamorphic(assembler);
    }

    pub unsafe fn KeyedHasIC_PolymorphicName(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_keyed_has_ic_polymorphic_name(assembler);
    }

    pub unsafe fn LoadGlobalIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic(assembler, TypeofMode::NotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic(assembler, TypeofMode::Inside);
    }

    pub unsafe fn LoadGlobalICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic_trampoline(assembler, TypeofMode::NotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic_trampoline(assembler, TypeofMode::Inside);
    }

    pub unsafe fn LoadGlobalICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic_baseline(assembler, TypeofMode::NotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_load_global_ic_baseline(assembler, TypeofMode::Inside);
    }

    pub unsafe fn LookupGlobalIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_global_ic(assembler, TypeofMode::NotInside);
    }

    pub unsafe fn LookupGlobalICTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_global_ic_trampoline(assembler, TypeofMode::NotInside);
    }

    pub unsafe fn LookupGlobalICBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_global_ic_baseline(assembler, TypeofMode::NotInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_global_ic(assembler, TypeofMode::Inside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_global_ic_trampoline(assembler, TypeofMode::Inside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_global_ic_baseline(assembler, TypeofMode::Inside);
    }

    pub unsafe fn LookupContextNoCellTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_trampoline(
            assembler,
            TypeofMode::NotInside,
            ContextMode::NoContextCells,
        );
    }

    pub unsafe fn LookupContextTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_trampoline(
            assembler,
            TypeofMode::NotInside,
            ContextMode::HasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_baseline(
            assembler,
            TypeofMode::NotInside,
            ContextMode::NoContextCells,
        );
    }

    pub unsafe fn LookupScriptContextBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_baseline(
            assembler,
            TypeofMode::NotInside,
            ContextMode::HasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_trampoline(
            assembler,
            TypeofMode::Inside,
            ContextMode::NoContextCells,
        );
    }

    pub unsafe fn LookupContextInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_trampoline(
            assembler,
            TypeofMode::Inside,
            ContextMode::HasContextCells,
        );
    }

    pub unsafe fn LookupContextNoCellInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_baseline(assembler, TypeofMode::Inside, ContextMode::NoContextCells);
    }

    pub unsafe fn LookupContextInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AccessorAssembler::construct(state));
        AccessorAssembler::generate_lookup_context_baseline(
            assembler,
            TypeofMode::Inside,
            ContextMode::HasContextCells,
        );
    }
}
