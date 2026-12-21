// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-ic-gen.cc

use crate::src::builtins::builtins::Generate;
use crate::src::common::globals::{ContextMode, TypeofMode};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::ic::accessor_assembler::{AccessorAssembler, FieldKind, FieldLocation};
use rt::{Place as _, Ptr, Text as _};

pub const NOT_SPECIFIED_FIELD_INDEX: i32 = AccessorAssembler::NOT_SPECIFIED_FIELD_INDEX;

impl Generate {
    pub unsafe fn LoadIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic();
    }

    pub unsafe fn LoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_megamorphic();
    }

    pub unsafe fn LoadIC_Handler(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_handler();
    }

    pub unsafe fn LoadIC_Noninlined(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_noninlined();
    }

    pub unsafe fn LoadIC_NoFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_no_feedback();
    }

    pub unsafe fn LoadICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_trampoline();
    }

    pub unsafe fn LoadICUninitializedBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_uninitialized_baseline();
    }

    pub unsafe fn LoadICInObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(
            FieldLocation::InObject,
            FieldKind::NonDouble,
            NOT_SPECIFIED_FIELD_INDEX,
        );
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(
            FieldLocation::OutOfObject,
            FieldKind::NonDouble,
            NOT_SPECIFIED_FIELD_INDEX,
        );
    }

    pub unsafe fn LoadICDoubleFieldBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(
            FieldLocation::NotSpecified,
            FieldKind::Double,
            NOT_SPECIFIED_FIELD_INDEX,
        );
    }

    pub unsafe fn LoadICInObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 0);
    }

    pub unsafe fn LoadICInObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 1);
    }

    pub unsafe fn LoadICInObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 2);
    }

    pub unsafe fn LoadICInObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 3);
    }

    pub unsafe fn LoadICInObjectNonDoubleField4Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 4);
    }

    pub unsafe fn LoadICInObjectNonDoubleField5Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 5);
    }

    pub unsafe fn LoadICInObjectNonDoubleField6Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 6);
    }

    pub unsafe fn LoadICInObjectNonDoubleField7Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::InObject, FieldKind::NonDouble, 7);
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField0Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::OutOfObject, FieldKind::NonDouble, 0);
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField1Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::OutOfObject, FieldKind::NonDouble, 1);
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField2Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::OutOfObject, FieldKind::NonDouble, 2);
    }

    pub unsafe fn LoadICOutOfObjectNonDoubleField3Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_field_baseline(FieldLocation::OutOfObject, FieldKind::NonDouble, 3);
    }

    pub unsafe fn LoadICConstantFromPrototypeBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_constant_from_prototype_baseline();
    }

    pub unsafe fn LoadICStringLengthBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_string_length_baseline();
    }

    pub unsafe fn LoadICGenericBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_generic_baseline();
    }

    pub unsafe fn LoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_ic_trampoline_megamorphic();
    }

    pub unsafe fn LoadSuperIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_super_ic();
    }

    pub unsafe fn LoadSuperICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_super_ic_baseline();
    }

    pub unsafe fn KeyedLoadIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic();
    }

    pub unsafe fn KeyedLoadIC_Handler(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic_handler();
    }

    pub unsafe fn EnumeratedKeyedLoadIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_enumerated_keyed_load_ic();
    }

    pub unsafe fn EnumeratedKeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_enumerated_keyed_load_ic_baseline();
    }

    pub unsafe fn KeyedLoadIC_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic_megamorphic();
    }

    pub unsafe fn KeyedLoadIC_PolymorphicName(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic_polymorphic_name();
    }

    pub unsafe fn KeyedLoadICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic_trampoline();
    }

    pub unsafe fn KeyedLoadICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic_baseline();
    }

    pub unsafe fn KeyedLoadICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_load_ic_trampoline_megamorphic();
    }

    pub unsafe fn LoadGlobalIC_NoFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic_no_feedback();
    }

    pub unsafe fn StoreGlobalIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_global_ic();
    }

    pub unsafe fn StoreGlobalICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_global_ic_trampoline();
    }

    pub unsafe fn StoreGlobalICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_global_ic_baseline();
    }

    pub unsafe fn StoreIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_ic();
    }

    pub unsafe fn StoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_ic_megamorphic();
    }

    pub unsafe fn StoreIC_Handler(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_ic_handler();
    }

    pub unsafe fn StoreICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_ic_trampoline();
    }

    pub unsafe fn StoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_ic_trampoline_megamorphic();
    }

    pub unsafe fn StoreICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_ic_baseline();
    }

    pub unsafe fn DefineNamedOwnIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_named_own_ic(false);
    }

    pub unsafe fn DefineNamedOwnICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_named_own_ic_trampoline(false);
    }

    pub unsafe fn DefineNamedOwnICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_named_own_ic_baseline(false);
    }

    pub unsafe fn DefineNamedOwnInLiteralIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_named_own_ic(true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_named_own_ic_trampoline(true);
    }

    pub unsafe fn DefineNamedOwnInLiteralICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_named_own_ic_baseline(true);
    }

    pub unsafe fn KeyedStoreIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_store_ic();
    }

    pub unsafe fn KeyedStoreICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_store_ic_trampoline();
    }

    pub unsafe fn KeyedStoreICTrampoline_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_store_ic_trampoline_megamorphic();
    }

    pub unsafe fn KeyedStoreICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_store_ic_baseline();
    }

    pub unsafe fn DefineKeyedOwnIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_keyed_own_ic();
    }

    pub unsafe fn DefineKeyedOwnICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_keyed_own_ic_trampoline();
    }

    pub unsafe fn DefineKeyedOwnICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_define_keyed_own_ic_baseline();
    }

    pub unsafe fn StoreInArrayLiteralIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_in_array_literal_ic();
    }

    pub unsafe fn StoreInArrayLiteralICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_store_in_array_literal_ic_baseline();
    }

    pub unsafe fn CloneObjectIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_clone_object_ic();
    }

    pub unsafe fn CloneObjectICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_clone_object_ic_baseline();
    }

    pub unsafe fn CloneObjectIC_Slow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_clone_object_ic_slow();
    }

    pub unsafe fn KeyedHasIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_has_ic();
    }

    pub unsafe fn KeyedHasICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_has_ic_baseline();
    }

    pub unsafe fn KeyedHasIC_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_has_ic_megamorphic();
    }

    pub unsafe fn KeyedHasIC_PolymorphicName(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_keyed_has_ic_polymorphic_name();
    }

    pub unsafe fn LoadGlobalIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic(TypeofMode::NotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic(TypeofMode::Inside);
    }

    pub unsafe fn LoadGlobalICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic_trampoline(TypeofMode::NotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic_trampoline(TypeofMode::Inside);
    }

    pub unsafe fn LoadGlobalICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic_baseline(TypeofMode::NotInside);
    }

    pub unsafe fn LoadGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_load_global_ic_baseline(TypeofMode::Inside);
    }

    pub unsafe fn LookupGlobalIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_global_ic(TypeofMode::NotInside);
    }

    pub unsafe fn LookupGlobalICTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_global_ic_trampoline(TypeofMode::NotInside);
    }

    pub unsafe fn LookupGlobalICBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_global_ic_baseline(TypeofMode::NotInside);
    }

    pub unsafe fn LookupGlobalICInsideTypeof(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_global_ic(TypeofMode::Inside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_global_ic_trampoline(TypeofMode::Inside);
    }

    pub unsafe fn LookupGlobalICInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_global_ic_baseline(TypeofMode::Inside);
    }

    pub unsafe fn LookupContextNoCellTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_trampoline(TypeofMode::NotInside, ContextMode::NoContextCells);
    }

    pub unsafe fn LookupContextTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_trampoline(TypeofMode::NotInside, ContextMode::HasContextCells);
    }

    pub unsafe fn LookupContextNoCellBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_baseline(TypeofMode::NotInside, ContextMode::NoContextCells);
    }

    pub unsafe fn LookupScriptContextBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_baseline(TypeofMode::NotInside, ContextMode::HasContextCells);
    }

    pub unsafe fn LookupContextNoCellInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_trampoline(TypeofMode::Inside, ContextMode::NoContextCells);
    }

    pub unsafe fn LookupContextInsideTypeofTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_trampoline(TypeofMode::Inside, ContextMode::HasContextCells);
    }

    pub unsafe fn LookupContextNoCellInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_baseline(TypeofMode::Inside, ContextMode::NoContextCells);
    }

    pub unsafe fn LookupContextInsideTypeofBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AccessorAssembler::construct(state));
        assembler.generate_lookup_context_baseline(TypeofMode::Inside, ContextMode::HasContextCells);
    }
}
