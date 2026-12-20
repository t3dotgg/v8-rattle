// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/subtyping-unittest.cc

use crate::lib::initializer_list::{InitializerListValueType, initializer_list};
use crate::lib::iterator::{__wrap_iter, begin_const, end_const};
use crate::lib::memory::{UniquePtrWasmSubtypingTestSubtypingTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::VectorValueTypeAllocator;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::struct_types::{ComputeOffsets, StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage};
use crate::src::wasm::value_type::{
    Exactness, GenericKind, IndependentHeapType, ModuleTypeIndex, NO_SUPER_TYPE, Nullability, RefTypeKind, TypeIndex,
    ValueType, ValueTypeBase, WASM_ANY_REF, WASM_ANY_REF_STATIC, WASM_ARRAY_REF, WASM_ARRAY_REF_STATIC, WASM_BOTTOM,
    WASM_BOTTOM_STATIC, WASM_CONT_REF, WASM_CONT_REF_STATIC, WASM_EQ_REF, WASM_EQ_REF_STATIC, WASM_EXN_REF,
    WASM_EXTERN_REF, WASM_EXTERN_REF_STATIC, WASM_F64, WASM_FUNC_REF, WASM_FUNC_REF_STATIC, WASM_I31_REF,
    WASM_I31_REF_STATIC, WASM_I32, WASM_I64, WASM_NULL_CONT_REF, WASM_NULL_CONT_REF_STATIC, WASM_NULL_EXN_REF,
    WASM_NULL_EXTERN_REF, WASM_NULL_EXTERN_REF_STATIC, WASM_NULL_FUNC_REF, WASM_NULL_FUNC_REF_STATIC, WASM_NULL_REF,
    WASM_NULL_REF_STATIC, WASM_NULL_WAITQUEUE_REF, WASM_NULL_WAITQUEUE_REF_STATIC, WASM_REF_I31, WASM_REF_I31_STATIC,
    WASM_REF_NONE, WASM_REF_NONE_STATIC, WASM_REF_NULL_EXTERN_STRING, WASM_REF_NULL_EXTERN_STRING_STATIC,
    WASM_REF_STRING, WASM_S128, WASM_SHARED_ANY_REF, WASM_STRING_REF, WASM_STRING_VIEW_ITER, WASM_STRING_VIEW_WTF16,
    WASM_STRING_VIEW_WTF8, WASM_STRUCT_REF, WASM_STRUCT_REF_STATIC, WASM_TOP, WASM_TOP_STATIC, WASM_WAITQUEUE_REF,
    WASM_WAITQUEUE_REF_STATIC, generic_kind,
};
use crate::src::wasm::wasm_module::{WasmModule, WasmModuleSignatureStorage};
use crate::src::wasm::wasm_subtyping::{
    equivalent_types, equivalent_types_with_module2, heap_types_unrelated, intersection, is_subtype_of_value_type,
    is_subtype_of_value_type_with_super_module, union_, valid_subtype_definition,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_subtyping_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl WasmSubtypingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const WASM_SUBTYPING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTestVtable {
    pub destroy: unsafe fn(*mut WasmSubtypingTest),
    pub delete: unsafe fn(*mut WasmSubtypingTest),
    pub set_up: unsafe fn(*mut WasmSubtypingTest),
    pub tear_down: unsafe fn(*mut WasmSubtypingTest),
    pub test_body: unsafe fn(*mut WasmSubtypingTest),
    pub setup: unsafe fn(*mut WasmSubtypingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SUBTYPING_TEST_VTABLE: rt::Const<(rt::VTable<WasmSubtypingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmSubtypingTestVtable {
            destroy: WasmSubtypingTest::destroy,
            delete: |p0| unsafe {
                WasmSubtypingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[inline]
pub unsafe fn ref_s(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Struct)
}

#[inline]
pub unsafe fn ref_a(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Array)
}

#[inline]
pub unsafe fn ref_f(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Function)
}

#[inline]
pub unsafe fn ref_c(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Cont)
}

#[inline]
pub unsafe fn ref_null_s(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Struct)
}

#[inline]
pub unsafe fn ref_null_a(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Array)
}

#[inline]
pub unsafe fn ref_null_f(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Function)
}

#[inline]
pub unsafe fn ref_null_c(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Cont)
}

pub unsafe fn mut_(type_: ValueType) -> pair<ValueType, bool> { pair::with_u1(type_, true) }

pub unsafe fn immut(type_: ValueType) -> pair<ValueType, bool> { pair::with_u1(type_, false) }

pub unsafe fn define_struct(
    module: *mut WasmModule,
    fields: InitializerListValueType,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    in_singleton_rec_group: bool,
) {
    let mut builder = StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::new_struct_type(
        &raw mut (*module).signature_storage,
        fields.size() as u32,
        false,
        is_shared,
    );
    for field in rt::values(fields.begin(), fields.end()) {
        StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::add_field(
            &raw mut builder,
            field.first,
            field.second,
            0,
        );
    }
    WasmModule::add_struct_type_for_testing(
        module,
        StructTypeBaseBuilderImplStructTypeWasmModuleSignatureStorage::build_struct_type(
            &raw mut builder,
            ComputeOffsets::ComputeOffsets,
        ),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        TypeCanonicalizer::add_recursive_singleton_group(get_type_canonicalizer(), module);
    }
}

pub unsafe fn define_array(
    module: *mut WasmModule,
    mut element_type: pair<ValueType, bool>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    mut is_shared: StrongAlias<SharedFlagTag, bool>,
    in_singleton_rec_group: bool,
) {
    WasmModule::add_array_type_for_testing(
        module,
        WasmModuleSignatureStorage::make_value_type(
            &raw mut (*module).signature_storage,
            &raw mut element_type.first,
            &raw mut element_type.second,
            &raw mut is_shared,
        ),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        TypeCanonicalizer::add_recursive_singleton_group(get_type_canonicalizer(), module);
    }
}

pub unsafe fn define_signature(
    module: *mut WasmModule,
    params: initializer_list<ValueType>,
    returns: initializer_list<ValueType>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    in_singleton_rec_group: bool,
) {
    WasmModule::add_signature_for_testing(
        module,
        Signature::<ValueType>::build::<WasmModuleSignatureStorage>(
            &raw mut (*module).signature_storage,
            returns,
            params,
        ),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 1);
    }
}

pub unsafe fn define_cont(
    module: *mut WasmModule,
    mut cont: ModuleTypeIndex,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: StrongAlias<SharedFlagTag, bool>,
) {
    WasmModule::add_cont_type_for_testing(
        module,
        WasmModuleSignatureStorage::make(&raw mut (*module).signature_storage, &raw mut cont),
        supertype,
        is_final,
        is_shared,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTestSubtypingTest {
    pub base: WasmSubtypingTest,
}

impl WasmSubtypingTestSubtypingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(module1_ = WasmModule::construct());
        rt::object!(module2_ = WasmModule::construct());
        let module1 = module1_;
        let module2 = module2_;
        // Set up two identical modules.
        {
            let mut t = rt::room!([*mut WasmModule; 2]);
            *(&raw mut t as *mut *mut WasmModule) = module1;
            *(&raw mut t as *mut *mut WasmModule).add(1) = module2;
            let range =
                initializer_list::<*mut WasmModule> { __begin: &raw mut t as *const *mut WasmModule, __size: 2 };
            for module in rt::values(range.begin(), range.end()) {
                // Three mutually recursive types.
                // 0
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 1
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 2
                define_array(
                    module,
                    immut(ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 3);
                // 3
                define_array(
                    module,
                    immut(ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                    ModuleTypeIndex { base: TypeIndex { index: 2 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 4
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(ref_a(3, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(WASM_F64.to_value_type()),
                        ] as *const [pair<ValueType, bool>; 3]
                            as *const pair<ValueType, bool>,
                        __size: 3,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 5
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 6
                define_array(
                    module,
                    mut_(WASM_I32.to_value_type()),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 7
                define_array(
                    module,
                    immut(WASM_I32.to_value_type()),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 8
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(8, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 9
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(8, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 8 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 10
                define_signature(
                    module,
                    initializer_list::<ValueType>::new(),
                    initializer_list::<ValueType>::new(),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 11
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 12
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type(), WASM_I32.to_value_type()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size: 2,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 13
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 14
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 13 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 15
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 16
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ref_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 15 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 17
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // Rec. group.
                // 18
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 19
                define_array(
                    module,
                    mut_(ref_null_f(21, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 20
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 21
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 20 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 4);
                // Identical rec. group.
                // 22
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 23
                define_array(
                    module,
                    mut_(ref_null_f(25, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 24
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 25
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 24 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 4);
                // Nonidentical rec. group: the last function extends a type outside the
                // recursive group.
                // 26
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 27
                define_array(
                    module,
                    mut_(ref_null_f(29, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 28
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 29
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 20 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 4);
                // 30
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(WASM_I32.to_value_type()),
                            immut(ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 18 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 31
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[
                            mut_(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false))),
                            immut(WASM_S128.to_value_type()),
                        ] as *const [pair<ValueType, bool>; 3]
                            as *const pair<ValueType, bool>,
                        __size: 3,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // Final types
                // 32
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    true,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 33
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type()), mut_(WASM_I64.to_value_type())]
                            as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 32 } },
                    true,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 34
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    true,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 35
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // Shared types.
                // 36
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 37
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type()), mut_(WASM_I64.to_value_type())]
                            as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 36 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    true,
                );
                // 38
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(true),
                    true,
                );
                // 39
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type()), mut_(WASM_I64.to_value_type())]
                            as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 38 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(true),
                    true,
                );
                // 40
                define_struct(
                    module,
                    InitializerListValueType {
                        __begin: &[mut_(WASM_I32.to_value_type())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(true),
                    true,
                );
                // 41
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(true),
                    true,
                );
                // Continuation types (switching group)
                // 42
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[ref_null_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 43
                define_signature(
                    module,
                    initializer_list::<ValueType> {
                        __begin: &[ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin: &[WASM_I32.to_value_type()] as *const [ValueType; 1] as *const ValueType,
                        __size: 1,
                    },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    false,
                );
                // 44
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 42 } },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                );
                // 45
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 43 } },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                );
                TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 4);
                // Continuation types, functions outside the group
                // 46
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 42 } },
                    NO_SUPER_TYPE,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                );
                // 47
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 43 } },
                    ModuleTypeIndex { base: TypeIndex { index: 45 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                );
                TypeCanonicalizer::add_recursive_group_wasm_module(get_type_canonicalizer(), module, 2);
            }
        }
        // Value types are unrelated, except if they are equal.
        for subtype in rt::values_in(NUMERIC_TYPES.p()) {
            for supertype in rt::values_in(NUMERIC_TYPES.p()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"IsSubtypeOf(subtype, supertype, module1)".as_ptr(),
                        c"subtype == supertype".as_ptr(),
                        &is_subtype_of_value_type(subtype, supertype, module1),
                        &subtype.eq(supertype),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                298,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"IsSubtypeOf(subtype, supertype, module1, module2)".as_ptr(),
                        c"subtype == supertype".as_ptr(),
                        &is_subtype_of_value_type_with_super_module(subtype, supertype, module1, module2),
                        &subtype.eq(supertype),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                298,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        // Value types are unrelated with reference types.
        for value_type in rt::values_in(NUMERIC_TYPES.p()) {
            for ref_type in rt::values_in(REF_TYPES.p()) {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                value_type, ref_type, module1
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                305,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(value_type, ref_type, module1)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                                value_type, ref_type, module1, module2
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                305,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(value_type, ref_type, module1, module2)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                ref_type, value_type, module1
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                306,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(ref_type, value_type, module1)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                                ref_type, value_type, module1, module2
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                306,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(ref_type, value_type, module1, module2)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        for ref_type in rt::values_in(REF_TYPES.p()) {
            let inexact_ref_type = ref_type.as_exact(Exactness::AnySubtype);
            let is_defined_func = inexact_ref_type
                .eq(ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || inexact_ref_type.eq(ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
            let is_defined_struct = inexact_ref_type
                .eq(ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || inexact_ref_type.eq(ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
            let is_defined_array = inexact_ref_type
                .eq(ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || inexact_ref_type.eq(ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
            let is_defined_cont = inexact_ref_type
                .eq(ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || inexact_ref_type.eq(ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)));
            let is_extern = WASM_EXTERN_REF.base.eq(ref_type)
                || WASM_NULL_EXTERN_REF.base.eq(ref_type)
                || WASM_REF_NULL_EXTERN_STRING.base.eq(ref_type);
            let is_any_func =
                WASM_FUNC_REF.base.eq(ref_type) || WASM_NULL_FUNC_REF.base.eq(ref_type) || is_defined_func;
            let is_string_view = WASM_STRING_VIEW_ITER.base.eq(ref_type)
                || WASM_STRING_VIEW_WTF8.base.eq(ref_type)
                || WASM_STRING_VIEW_WTF16.base.eq(ref_type);
            let is_any_cont =
                WASM_CONT_REF.base.eq(ref_type) || WASM_NULL_CONT_REF.base.eq(ref_type) || is_defined_cont;
            let is_exn = WASM_EXN_REF.base.eq(ref_type) || WASM_NULL_EXN_REF.base.eq(ref_type);
            let is_waitqueue = WASM_WAITQUEUE_REF.base.eq(ref_type) || WASM_NULL_WAITQUEUE_REF.base.eq(ref_type);
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                    335,
                    {
                        add_str_move(t_2.p(), c"ref_type: ".as_ptr(), {
                            ValueTypeBase::name(t.p(), &raw const ref_type.base);
                            t.live()
                        });
                        t_2.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            // Concrete reference types, i31ref, structref and arrayref are subtypes
            // of eqref, externref/funcref/anyref/exnref/functions are not.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(&raw mut gtest_ar, c"IsSubtypeOf(ref_type, kWasmEqRef, module1)".as_ptr(), c"ref_type != kWasmAnyRef && !is_any_func && !is_extern && !is_string_view && ref_type != kWasmStringRef && !is_exn && !is_any_cont && !is_waitqueue".as_ptr(), &is_subtype_of_value_type(ref_type, WASM_EQ_REF.base.to_value_type(), module1), &(!WASM_ANY_REF.base.eq(ref_type) && !is_any_func && !is_extern && !is_string_view && !WASM_STRING_REF.base.eq(ref_type) && !is_exn && !is_any_cont && !is_waitqueue));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            341,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(&raw mut gtest_ar, c"IsSubtypeOf(ref_type, kWasmEqRef, module1, module2)".as_ptr(), c"ref_type != kWasmAnyRef && !is_any_func && !is_extern && !is_string_view && ref_type != kWasmStringRef && !is_exn && !is_any_cont && !is_waitqueue".as_ptr(), &is_subtype_of_value_type_with_super_module(ref_type, WASM_EQ_REF.base.to_value_type(), module1, module2), &(!WASM_ANY_REF.base.eq(ref_type) && !is_any_func && !is_extern && !is_string_view && !WASM_STRING_REF.base.eq(ref_type) && !is_exn && !is_any_cont && !is_waitqueue));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            341,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Struct types are subtypes of structref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmStructRef, module1)".as_ptr(),
                    c"ref_type == kWasmStructRef || ref_type == kWasmNullRef || is_defined_struct".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_STRUCT_REF.base.to_value_type(), module1),
                    &(WASM_STRUCT_REF.base.eq(ref_type) || WASM_NULL_REF.base.eq(ref_type) || is_defined_struct),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            345,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmStructRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmStructRef || ref_type == kWasmNullRef || is_defined_struct".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_STRUCT_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &(WASM_STRUCT_REF.base.eq(ref_type) || WASM_NULL_REF.base.eq(ref_type) || is_defined_struct),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            345,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Array types are subtypes of arrayref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmArrayRef, module1)".as_ptr(),
                    c"ref_type == kWasmArrayRef || ref_type == kWasmNullRef || is_defined_array".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_ARRAY_REF.base.to_value_type(), module1),
                    &(WASM_ARRAY_REF.base.eq(ref_type) || WASM_NULL_REF.base.eq(ref_type) || is_defined_array),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmArrayRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmArrayRef || ref_type == kWasmNullRef || is_defined_array".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_ARRAY_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &(WASM_ARRAY_REF.base.eq(ref_type) || WASM_NULL_REF.base.eq(ref_type) || is_defined_array),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Functions are subtypes of funcref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmFuncRef, module1)".as_ptr(),
                    c"is_any_func".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_FUNC_REF.base.to_value_type(), module1),
                    &raw const is_any_func,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            351,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmFuncRef, module1, module2)".as_ptr(),
                    c"is_any_func".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_FUNC_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &raw const is_any_func,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            351,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Each reference type is a subtype of itself.
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                            ref_type, ref_type, module1
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                __size: 47,
                                _of: std::marker::PhantomData,
                            },
                            353,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsSubtypeOf(ref_type, ref_type, module1)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                            ref_type, ref_type, module1, module2
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                __size: 47,
                                _of: std::marker::PhantomData,
                            },
                            353,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsSubtypeOf(ref_type, ref_type, module1, module2)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Each non-func, non-extern, non-exn, non-waitqueue, non-string-view,
            // non-cont reference type is a subtype of anyref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmAnyRef, module1)".as_ptr(),
                    c"!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont"
                        .as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_ANY_REF.base.to_value_type(), module1),
                    &(!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmAnyRef, module1, module2)".as_ptr(),
                    c"!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont"
                        .as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_ANY_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &(!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only anyref is a supertype of anyref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmAnyRef, ref_type, module1)".as_ptr(),
                    c"ref_type == kWasmAnyRef".as_ptr(),
                    &is_subtype_of_value_type(WASM_ANY_REF.base.to_value_type(), ref_type, module1),
                    &WASM_ANY_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            360,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmAnyRef, ref_type, module1, module2)".as_ptr(),
                    c"ref_type == kWasmAnyRef".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        WASM_ANY_REF.base.to_value_type(),
                        ref_type,
                        module1,
                        module2,
                    ),
                    &WASM_ANY_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            360,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only externref and nullexternref are subtypes of externref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmExternRef, module1)".as_ptr(),
                    c"is_extern".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_EXTERN_REF.base.to_value_type(), module1),
                    &raw const is_extern,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            362,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmExternRef, module1, module2)".as_ptr(),
                    c"is_extern".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_EXTERN_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &raw const is_extern,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            362,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only nullexternref is a subtype of nullexternref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullExternRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullExternRef".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_NULL_EXTERN_REF.base.to_value_type(), module1),
                    &WASM_NULL_EXTERN_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            364,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullExternRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullExternRef".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_NULL_EXTERN_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &WASM_NULL_EXTERN_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            364,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Each nullable non-func, non-extern reference type is a supertype of
            // nullref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullRef, ref_type, module1)".as_ptr(),
                    c"ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue"
                        .as_ptr(),
                    &is_subtype_of_value_type(WASM_NULL_REF.base.to_value_type(), ref_type, module1),
                    &(ref_type.base.is_nullable()
                        && !is_any_func
                        && !is_extern
                        && !is_exn
                        && !is_any_cont
                        && !is_waitqueue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullRef, ref_type, module1, module2)".as_ptr(),
                    c"ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue"
                        .as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        WASM_NULL_REF.base.to_value_type(),
                        ref_type,
                        module1,
                        module2,
                    ),
                    &(ref_type.base.is_nullable()
                        && !is_any_func
                        && !is_extern
                        && !is_exn
                        && !is_any_cont
                        && !is_waitqueue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only nullref is a subtype of nullref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullRef".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_NULL_REF.base.to_value_type(), module1),
                    &WASM_NULL_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            371,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullRef".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_NULL_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &WASM_NULL_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            371,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only nullable funcs are supertypes of nofunc.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullFuncRef, ref_type, module1)".as_ptr(),
                    c"ref_type.is_nullable() && is_any_func".as_ptr(),
                    &is_subtype_of_value_type(WASM_NULL_FUNC_REF.base.to_value_type(), ref_type, module1),
                    &(ref_type.base.is_nullable() && is_any_func),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            374,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullFuncRef, ref_type, module1, module2)".as_ptr(),
                    c"ref_type.is_nullable() && is_any_func".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        WASM_NULL_FUNC_REF.base.to_value_type(),
                        ref_type,
                        module1,
                        module2,
                    ),
                    &(ref_type.base.is_nullable() && is_any_func),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            374,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only nullfuncref is a subtype of nullfuncref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullFuncRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullFuncRef".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_NULL_FUNC_REF.base.to_value_type(), module1),
                    &WASM_NULL_FUNC_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            376,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullFuncRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullFuncRef".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_NULL_FUNC_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &WASM_NULL_FUNC_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            376,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only waitqueue and nullwaitqueue are subtypes of waitqueue.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmWaitqueueRef, module1)".as_ptr(),
                    c"is_waitqueue".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_WAITQUEUE_REF.base.to_value_type(), module1),
                    &raw const is_waitqueue,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            378,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmWaitqueueRef, module1, module2)".as_ptr(),
                    c"is_waitqueue".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_WAITQUEUE_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &raw const is_waitqueue,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            378,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Only nullwaitqueue is a subtype of nullwaitqueue.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullWaitqueueRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullWaitqueueRef".as_ptr(),
                    &is_subtype_of_value_type(ref_type, WASM_NULL_WAITQUEUE_REF.base.to_value_type(), module1),
                    &WASM_NULL_WAITQUEUE_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            381,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<bool, bool>(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullWaitqueueRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullWaitqueueRef".as_ptr(),
                    &is_subtype_of_value_type_with_super_module(
                        ref_type,
                        WASM_NULL_WAITQUEUE_REF.base.to_value_type(),
                        module1,
                        module2,
                    ),
                    &WASM_NULL_WAITQUEUE_REF.base.eq(ref_type),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            381,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Make sure symmetric relations are symmetric.
            for ref_type2 in rt::values_in(REF_TYPES.p()) {
                if ref_type.eq(ref_type2) {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                                    ref_type, ref_type2, module2, module1
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    386,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type, ref_type2, module2, module1)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                                    ref_type2, ref_type, module1, module2
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    387,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type2, ref_type, module1, module2)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                } else {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                                    ref_type, ref_type2, module2, module1
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    389,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type, ref_type2, module2, module1)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                                    ref_type2, ref_type, module1, module2
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    390,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type2, ref_type, module1, module2)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
        // The rest of ref. types are unrelated.
        {
            let mut t = rt::room!([IndependentHeapType; 4]);
            *(&raw mut t as *mut IndependentHeapType) = WASM_FUNC_REF;
            *(&raw mut t as *mut IndependentHeapType).add(1) = WASM_I31_REF;
            *(&raw mut t as *mut IndependentHeapType).add(2) = WASM_ARRAY_REF;
            *(&raw mut t as *mut IndependentHeapType).add(3) = WASM_EXN_REF;
            let range = initializer_list::<IndependentHeapType> {
                __begin: &raw mut t as *const IndependentHeapType,
                __size: 4,
            };
            for at_8 in rt::each(range.begin(), range.end()) {
                let type_1 = (*at_8).base.to_value_type();
                {
                    let mut t_2 = rt::room!([IndependentHeapType; 4]);
                    *(&raw mut t_2 as *mut IndependentHeapType) = WASM_FUNC_REF;
                    *(&raw mut t_2 as *mut IndependentHeapType).add(1) = WASM_I31_REF;
                    *(&raw mut t_2 as *mut IndependentHeapType).add(2) = WASM_ARRAY_REF;
                    *(&raw mut t_2 as *mut IndependentHeapType).add(3) = WASM_EXN_REF;
                    let range_2 = initializer_list::<IndependentHeapType> {
                        __begin: &raw mut t_2 as *const IndependentHeapType,
                        __size: 4,
                    };
                    for at_9 in rt::each(range_2.begin(), range_2.end()) {
                        let type_2 = (*at_9).base.to_value_type();
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<bool, bool>(
                                &raw mut gtest_ar,
                                c"IsSubtypeOf(type_1, type_2, module1)".as_ptr(),
                                c"type_1 == type_2".as_ptr(),
                                &is_subtype_of_value_type(type_1, type_2, module1),
                                &type_1.eq(type_2),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::construct(t_3.p());
                                    let a = t_3.live() as *const Message;
                                    AssertHelper::construct(
                                        t_4.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        400,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_4.live(), a);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::compare::<bool, bool>(
                                &raw mut gtest_ar,
                                c"IsSubtypeOf(type_1, type_2, module1, module2)".as_ptr(),
                                c"type_1 == type_2".as_ptr(),
                                &is_subtype_of_value_type_with_super_module(type_1, type_2, module1, module2),
                                &type_1.eq(type_2),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_4, AssertHelper);
                                    Message::construct(t_3.p());
                                    let a = t_3.live() as *const Message;
                                    AssertHelper::construct(
                                        t_4.p(),
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        400,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::assign(t_4.live(), a);
                                }
                            }
                        }
                    }
                }
            }
        }
        // Unrelated refs are unrelated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        405,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(0).ref_index(), refA(2).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_null_a(3, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_null_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        406,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refNullA(3).ref_index(), refNullS(1).ref_index(), module1)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // ref is a subtype of ref null for the same struct/array.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(0).ref_index(), refNullS(0).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), refNullS(0), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), refNullS(0), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(2).ref_index(), refNullA(2).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), refNullA(2), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), refNullA(2), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // ref null is not a subtype of ref for the same struct/array.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        411,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(0), refS(0), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        411,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(0), refS(0), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        412,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullA(2), refA(2), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        412,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullA(2), refA(2), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // ref is a subtype of ref null if the same is true for the underlying
        // structs/arrays.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_a(3, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(3).ref_index(), refNullA(2).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_a(3, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(3), refNullA(2), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_a(3, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(3), refNullA(2), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Prefix subtyping for structs.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refNullS(4).ref_index(), refNullS(0).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(0), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(0), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Mutable fields are invariant.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(5, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(0).ref_index(), refS(5).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Immutable fields are covariant.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        421,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(1).ref_index(), refS(0).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        421,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(1), refS(0), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        421,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(1), refS(0), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Prefix subtyping + immutable field covariance for structs.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_null_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        423,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refNullS(4).ref_index(), refNullS(1).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        423,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(1), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        423,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(1), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // No subtyping between mutable/immutable fields.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_a(7, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_a(6, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        425,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(7).ref_index(), refA(6).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_a(6, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_a(7, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        426,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(6).ref_index(), refA(7).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Recursive types.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(9, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(8, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(9).ref_index(), refS(8).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(9, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(8, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(9), refS(8), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(9, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(8, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(9), refS(8), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Function subtyping;
        // Unrelated function types are unrelated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(10).ref_index(), refF(11).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Function type with different parameter counts are unrelated.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(12, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(12).ref_index(), refF(11).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Parameter contravariance holds.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(14, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_f(13, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(14).ref_index(), refF(13).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(14, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(13, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(14), refF(13), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(14, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(13, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(14), refF(13), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Return type covariance holds.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(16, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_f(15, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(16).ref_index(), refF(15).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(16, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(15, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(16), refF(15), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(16, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(15, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(16), refF(15), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Identical types are subtype-related.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(10).ref_index(), refF(10).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), refF(10), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), refF(10), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(11).ref_index(), refF(11).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(11), refF(11), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(11), refF(11), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Continuation subtyping:
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(44).ref_index(), refC(44).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(44), refC(44), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(44), refC(44), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        445,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(44).ref_index(), refC(45).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        446,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(45).ref_index(), refC(45).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        446,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(45), refC(45), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        446,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(45), refC(45), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        447,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(45).ref_index(), refC(44).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refF(11), refC(44), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refNullC(44), refNullC(45), module1).type".as_ptr(),
                c"kWasmNullContRef".as_ptr(),
                &intersection(
                    ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_NULL_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refNullC(44), kWasmContRef, module1).type".as_ptr(),
                c"refNullC(44)".as_ptr(),
                &intersection(
                    ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_CONT_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                &ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refC(44), kWasmContRef, module1).type".as_ptr(),
                c"refC(44)".as_ptr(),
                &intersection(
                    ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_CONT_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                &ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refC(44), refC(45), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        454,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refNullC(44), kWasmNullContRef, module1).type".as_ptr(),
                c"kWasmNullContRef".as_ptr(),
                &intersection(
                    ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_NULL_CONT_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_NULL_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        455,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmContRef, kWasmNullContRef, module1).type".as_ptr(),
                c"kWasmNullContRef".as_ptr(),
                &intersection(WASM_CONT_REF.base.to_value_type(), WASM_NULL_CONT_REF.base.to_value_type(), module1)
                    .type_,
                WASM_NULL_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        456,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullContRef, kWasmContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &union_(WASM_NULL_CONT_REF.base.to_value_type(), WASM_CONT_REF.base.to_value_type(), module1).type_,
                WASM_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refNullC(44), kWasmContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &union_(
                    ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_CONT_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        459,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refC(44), kWasmContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &union_(
                    ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_CONT_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        460,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refNullC(44), refNullC(45), module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &union_(
                    ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refC(44), refC(45), module1).type".as_ptr(),
                c"kWasmContRef.AsNonNull()".as_ptr(),
                &union_(
                    ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_c(45, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &WASM_CONT_REF.as_non_null(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        462,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refNullC(44), kWasmNullContRef, module1).type".as_ptr(),
                c"refNullC(44)".as_ptr(),
                &union_(
                    ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_NULL_CONT_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                &ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        463,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmContRef, kWasmNullContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &union_(WASM_CONT_REF.base.to_value_type(), WASM_NULL_CONT_REF.base.to_value_type(), module1).type_,
                WASM_CONT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        464,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Canonicalization tests.

        // Groups should only be canonicalized to identical groups.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(22, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(22), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(22, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(22), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_a(19, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(23, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        470,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(23), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_a(19, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(23, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        470,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(23), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(20, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(24, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        471,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(24), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(20, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(24, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        471,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(24), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(21, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(25, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(25), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(21, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(25, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(25), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(26, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(26), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(26, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(26), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_a(19, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(27, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(27), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_a(19, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_a(27, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(27), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(20, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(28, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(28), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(20, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(28, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(28), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(21, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(29, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        477,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(29), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(21, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_f(29, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        477,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(29), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // A type should not be canonicalized to an identical one with a different
        // group structure.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(17), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(17), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // A subtype should also be subtype of an equivalent type.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(30).ref_index(), refS(18).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(18), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(18, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(18), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(22, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(30).ref_index(), refS(22).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(22, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(22), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(22, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(22), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(26, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(26), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(30, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_s(26, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(26), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Final types

        // A type is not a valid subtype of a final type.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(33, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(32, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        491,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(33).ref_index(), refS(32).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(32, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(34, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        492,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(34), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(32, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(34, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        492,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(34), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // A final and a non-final type are distinct.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(32, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(35, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(35), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(32, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(35, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(35), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Shared types */
        // A shared type can be a subtype of a shared type.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(39, StrongAlias::<SharedFlagTag, bool>::from_move(true)).ref_index(),
                        ref_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(true)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ValidSubtypeDefinition(refS(39, SharedFlag{true}).ref_index(), refS(38, SharedFlag{true}).ref_index(), module1)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(39, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(39, SharedFlag{true}), refS(38, SharedFlag{true}), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(39, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"IsSubtypeOf(refS(39, SharedFlag{true}), refS(38, SharedFlag{true}), module1, module2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // A shared type is not a valid subtype of a non-shared type and vice versa.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(39, StrongAlias::<SharedFlagTag, bool>::from_move(true)).ref_index(),
                        ref_s(36, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        500,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ValidSubtypeDefinition(refS(39, SharedFlag{true}).ref_index(), refS(36).ref_index(), module1)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(37, StrongAlias::<SharedFlagTag, bool>::from_move(false)).ref_index(),
                        ref_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(true)).ref_index(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        501,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"ValidSubtypeDefinition(refS(37).ref_index(), refS(38, SharedFlag{true}).ref_index(), module1)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Two shared types are identical. A shared and non-shared type are
        // distinct.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(38), refNullS(40), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(38), refNullS(40), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(36, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        505,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"EquivalentTypes(refNullS(36, SharedFlag{false}), refNullS(38, SharedFlag{true}), module1)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(36, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_null_s(38, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        505,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"EquivalentTypes(refNullS(36, SharedFlag{false}), refNullS(38, SharedFlag{true}), module1, module2)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Abstract types.
        let gen_: Option<unsafe fn(GenericKind, u8, u8) -> ValueType> = Some(ValueType::generic_plain);
        let ref_any = WASM_ANY_REF.as_non_null().base.to_value_type();
        let ref_any_shared: ValueType = rt::known(gen_)(
            generic_kind::ANY,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_eq = WASM_EQ_REF.as_non_null().base.to_value_type();
        let ref_eq_shared: ValueType = rt::known(gen_)(
            generic_kind::EQ,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_i31_shared: ValueType = rt::known(gen_)(
            generic_kind::I31,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_struct_shared: ValueType = rt::known(gen_)(
            generic_kind::STRUCT,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_array_shared: ValueType = rt::known(gen_)(
            generic_kind::ARRAY,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_none_shared: ValueType = rt::known(gen_)(
            generic_kind::NONE,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_func = WASM_FUNC_REF.as_non_null().base.to_value_type();
        let ref_func_shared: ValueType = rt::known(gen_)(
            generic_kind::FUNC,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_no_func_shared: ValueType = rt::known(gen_)(
            generic_kind::NO_FUNC,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_no_extern_shared: ValueType = rt::known(gen_)(
            generic_kind::NO_EXTERN,
            Nullability::NonNullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_null_func_shared: ValueType = rt::known(gen_)(
            generic_kind::FUNC,
            Nullability::Nullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_null_eq_shared: ValueType = rt::known(gen_)(
            generic_kind::EQ,
            Nullability::Nullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_null_extern_shared: ValueType = rt::known(gen_)(
            generic_kind::EXTERN,
            Nullability::Nullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_null_none_shared: ValueType = rt::known(gen_)(
            generic_kind::NONE,
            Nullability::Nullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_null_no_func_shared: ValueType = rt::known(gen_)(
            generic_kind::NO_FUNC,
            Nullability::Nullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        let ref_null_i31_shared: ValueType = rt::known(gen_)(
            generic_kind::I31,
            Nullability::Nullable as u8,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::from_move(true)),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_eq_shared,
                        ref_any_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        530,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAnyShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_eq_shared,
                        ref_any_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        530,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAnyShared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_eq_shared,
                        ref_any,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        531,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAny, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_eq_shared,
                        ref_any,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        531,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAny, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_eq,
                        ref_any_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEq, kRefAnyShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_eq,
                        ref_any_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEq, kRefAnyShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_func_shared,
                        ref_any_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefFuncShared, kRefAnyShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_func_shared,
                        ref_any_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefFuncShared, kRefAnyShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_none_shared,
                        ref_null_i31_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        534,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, kRefNullI31Shared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_none_shared,
                        ref_null_i31_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        534,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, kRefNullI31Shared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_no_func_shared,
                        ref_null_func_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        535,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, kRefNullFuncShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_no_func_shared,
                        ref_null_func_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        535,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, kRefNullFuncShared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_null_eq_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        536,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullEqShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_null_eq_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        536,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullEqShared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_none_shared,
                        ref_null_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        537,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, refNullS(40, SharedFlag{true}), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_none_shared,
                        ref_null_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        537,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, refNullS(40, SharedFlag{true}), module1, module2)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        WASM_EQ_REF.base.to_value_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        538,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kWasmEqRef, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        WASM_EQ_REF.base.to_value_type(),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        538,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kWasmEqRef, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_null_extern_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullExternShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_null_extern_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullExternShared, module1, module2)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_null_func_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        540,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kRefNullFuncShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        ref_null_func_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        540,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kRefNullFuncShared, module1, module2)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_no_func_shared,
                        ref_null_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        541,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refNullF(41, SharedFlag{true}), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_no_func_shared,
                        ref_null_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        541,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refNullF(41, SharedFlag{true}), module1, module2)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_no_func_shared,
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        542,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refF(41, SharedFlag{true}), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_no_func_shared,
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        542,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refF(41, SharedFlag{true}), module1, module2)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        WASM_SHARED_ANY_REF.base.to_value_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        543,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmSharedAnyRef, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        WASM_SHARED_ANY_REF.base.to_value_type(),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        543,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmSharedAnyRef, module1, module2)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        WASM_FUNC_REF.base.to_value_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        544,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmFuncRef, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true)),
                        WASM_FUNC_REF.base.to_value_type(),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        544,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmFuncRef, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_struct_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        545,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), kRefStructShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_struct_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        545,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), kRefStructShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_array_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), kRefArrayShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_array_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), kRefArrayShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_func_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), kRefFuncShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                        ref_func_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), kRefFuncShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Unions and intersections.

        // Distinct numeric types are unrelated.
        for type1 in rt::values_in(NUMERIC_TYPES.p()) {
            for type2 in rt::values_in(NUMERIC_TYPES.p()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, ValueType>(
                        &raw mut gtest_ar,
                        c"Union(type1, type2, module1).type".as_ptr(),
                        c"(type1 == type2 ? type1 : kWasmTop)".as_ptr(),
                        &union_(type1, type2, module1).type_,
                        &if type1.eq(type2) { type1 } else { WASM_TOP.base.to_value_type() },
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                554,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, ValueType>(
                        &raw mut gtest_ar,
                        c"Intersection(type1, type2, module1).type".as_ptr(),
                        c"(type1 == type2 ? type1 : kWasmBottom)".as_ptr(),
                        &intersection(type1, type2, module1).type_,
                        &if type1.eq(type2) { type1 } else { WASM_BOTTOM.base.to_value_type() },
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                555,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        // Numeric and reference types are unrelated.
        for type1 in rt::values_in(NUMERIC_TYPES.p()) {
            for type2 in rt::values_in(REF_TYPES.p()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Union(type1, type2, module1).type".as_ptr(),
                        c"kWasmTop".as_ptr(),
                        &union_(type1, type2, module1).type_,
                        WASM_TOP_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                561,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Intersection(type1, type2, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &intersection(type1, type2, module1).type_,
                        WASM_BOTTOM_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                562,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        // Reference type vs. itself and anyref.
        for type_ in rt::values_in(REF_TYPES.p()) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                    568,
                    {
                        ValueTypeBase::name(t.p(), &raw const type_.base);
                        t.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            let inexact_type = type_.as_exact(Exactness::AnySubtype);
            if WASM_STRING_VIEW_ITER.base.eq(type_)
                || WASM_STRING_VIEW_WTF8.base.eq(type_)
                || WASM_STRING_VIEW_WTF16.base.eq(type_)
            {
                // String views aren't subtypes of any nor supertypes of null.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Intersection(type, kWasmAnyRef, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &intersection(type_, WASM_ANY_REF.base.to_value_type(), module1).type_,
                        WASM_BOTTOM_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                573,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Intersection(type, kWasmNullRef, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &intersection(type_, WASM_NULL_REF.base.to_value_type(), module1).type_,
                        WASM_BOTTOM_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                574,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else if WASM_FUNC_REF.base.eq(type_)
                || WASM_NULL_FUNC_REF.base.eq(type_)
                || inexact_type.eq(ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || inexact_type.eq(ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || WASM_EXTERN_REF.base.eq(type_)
                || WASM_NULL_EXTERN_REF.base.eq(type_)
                || WASM_REF_NULL_EXTERN_STRING.base.eq(type_)
                || WASM_CONT_REF.base.eq(type_)
                || WASM_NULL_CONT_REF.base.eq(type_)
                || WASM_EXN_REF.base.eq(type_)
                || WASM_NULL_EXN_REF.base.eq(type_)
                || WASM_WAITQUEUE_REF.base.eq(type_)
                || WASM_NULL_WAITQUEUE_REF.base.eq(type_)
                || inexact_type.eq(ref_null_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
                || inexact_type.eq(ref_c(44, StrongAlias::<SharedFlagTag, bool>::from_move(false)))
            {
                // func, cont and extern types don't share the same type hierarchy as
                // anyref.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Union(type, kWasmAnyRef, module1).type".as_ptr(),
                        c"kWasmTop".as_ptr(),
                        &union_(type_, WASM_ANY_REF.base.to_value_type(), module1).type_,
                        WASM_TOP_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                586,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Intersection(type, kWasmAnyRef, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &intersection(type_, WASM_ANY_REF.base.to_value_type(), module1).type_,
                        WASM_BOTTOM_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                587,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Union(kWasmAnyRef, type, module1).type".as_ptr(),
                        c"kWasmAnyRef".as_ptr(),
                        &union_(WASM_ANY_REF.base.to_value_type(), type_, module1).type_,
                        WASM_ANY_REF_STATIC.p(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                589,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, ValueType>(
                        &raw mut gtest_ar,
                        c"Intersection(kWasmAnyRef, type, module1).type".as_ptr(),
                        c"type".as_ptr(),
                        &intersection(WASM_ANY_REF.base.to_value_type(), type_, module1).type_,
                        &raw const type_,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                590,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, IndependentHeapType>(
                        &raw mut gtest_ar,
                        c"Union(kWasmAnyRef.AsNonNull(), type, module1).type".as_ptr(),
                        c"type.is_nullable() ? kWasmAnyRef : kWasmAnyRef.AsNonNull()".as_ptr(),
                        &union_(WASM_ANY_REF.as_non_null().base.to_value_type(), type_, module1).type_,
                        &if type_.base.is_nullable() { WASM_ANY_REF } else { WASM_ANY_REF.as_non_null() },
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                592,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, ValueType>(
                        &raw mut gtest_ar,
                        c"Intersection(kWasmAnyRef.AsNonNull(), type, module1).type".as_ptr(),
                        c"type != kWasmNullRef ? type.AsNonNull() : kWasmBottom".as_ptr(),
                        &intersection(WASM_ANY_REF.as_non_null().base.to_value_type(), type_, module1).type_,
                        &if !WASM_NULL_REF.base.eq(type_) {
                            type_.as_non_null()
                        } else {
                            WASM_BOTTOM.base.to_value_type()
                        },
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                594,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        // Exact and inexact versions of the same type
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refF(11), refF(11).AsExact(), module1).type".as_ptr(),
                c"refF(11)".as_ptr(),
                &union_(
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refF(11), refF(11).AsExact(), module1).type".as_ptr(),
                c"refF(11).AsExact()".as_ptr(),
                &intersection(
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        600,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refNullS(0), refNullS(0).AsExact(), module1).type".as_ptr(),
                c"refNullS(0)".as_ptr(),
                &union_(
                    ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refNullS(0), refNullS(0).AsExact(), module1).type".as_ptr(),
                c"refNullS(0).AsExact()".as_ptr(),
                &intersection(
                    ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        602,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, refF(11).AsExact(), module1).type".as_ptr(),
                c"refNullF(11).AsExact()".as_ptr(),
                &union_(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, refF(11).AsExact(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        604,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refF(11).AsExact(), refNullF(11).AsExact(), module1).type".as_ptr(),
                c"refNullF(11).AsExact()".as_ptr(),
                &union_(
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refF(11).AsExact(), refNullF(11).AsExact(), module1).type".as_ptr(),
                c"refF(11).AsExact()".as_ptr(),
                &intersection(
                    ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        606,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Abstract types vs abstract types.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &union_(WASM_EQ_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1).type_,
                WASM_EQ_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        609,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &union_(WASM_EQ_REF.base.to_value_type(), WASM_I31_REF.base.to_value_type(), module1).type_,
                WASM_EQ_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &union_(WASM_EQ_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_EQ_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        611,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &union_(WASM_EQ_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_EQ_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        612,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmStructRef.AsCanBeI31()".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), WASM_I31_REF.base.to_value_type(), module1).type_,
                &WASM_STRUCT_REF.as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        613,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonI31()".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                &WASM_EQ_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_STRUCT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        615,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref.AsNonNull(), kWasmArrayRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmArrayRef.AsNonNull().AsCanBeI31()".as_ptr(),
                &union_(
                    WASM_I31_REF.as_non_null().base.to_value_type(),
                    WASM_ARRAY_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                &WASM_ARRAY_REF.as_non_null().as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        617,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmI31Ref".as_ptr(),
                &union_(WASM_I31_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_I31_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        618,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &union_(WASM_ARRAY_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_ARRAY_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        619,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef.AsNonNull(), kWasmI31Ref.AsNonNull(), module1).type".as_ptr(),
                c"kWasmStructRef.AsNonNull().AsCanBeI31()".as_ptr(),
                &union_(
                    WASM_STRUCT_REF.as_non_null().base.to_value_type(),
                    WASM_I31_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                &WASM_STRUCT_REF.as_non_null().as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref.AsNonNull(), kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmArrayRef.AsCanBeI31()".as_ptr(),
                &union_(WASM_I31_REF.as_non_null().base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1)
                    .type_,
                &WASM_ARRAY_REF.as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        622,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmAnyRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmAnyRef".as_ptr(),
                &union_(WASM_ANY_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_ANY_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        623,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmExternRef, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmExternRef".as_ptr(),
                &union_(WASM_EXTERN_REF.base.to_value_type(), WASM_NULL_EXTERN_REF.base.to_value_type(), module1).type_,
                WASM_EXTERN_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmRefNullExternString".as_ptr(),
                &union_(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_REF_NULL_EXTERN_STRING_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        625,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString.AsNonNull(), kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmRefNullExternString".as_ptr(),
                &union_(
                    WASM_REF_NULL_EXTERN_STRING.as_non_null().base.to_value_type(),
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_REF_NULL_EXTERN_STRING_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmExternRef, module1).type".as_ptr(),
                c"kWasmExternRef".as_ptr(),
                &union_(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_EXTERN_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_REF_NULL_EXTERN_STRING.base.to_value_type(), WASM_ANY_REF.base.to_value_type(), module1)
                    .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_REF_NULL_EXTERN_STRING.base.to_value_type(), WASM_FUNC_REF.base.to_value_type(), module1)
                    .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        630,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Imported strings and stringref represent the same values. Still, they are
        // in different type hierarchies and therefore incompatible (e.g. due to
        // different null representation).
        // (There is no interoperability between stringref and imported strings as
        // they are competing proposals.)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_STRING_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        636,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString.AsNonNull(), kWasmStringRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(
                    WASM_REF_NULL_EXTERN_STRING.as_non_null().base.to_value_type(),
                    WASM_STRING_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        638,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmNullFuncRef, module1).type".as_ptr(),
                c"kWasmFuncRef".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), WASM_NULL_FUNC_REF.base.to_value_type(), module1).type_,
                WASM_FUNC_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        639,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        641,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), WASM_ANY_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), WASM_EQ_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        643,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmAnyRef".as_ptr(),
                &union_(WASM_STRING_REF.base.to_value_type(), WASM_ANY_REF.base.to_value_type(), module1).type_,
                WASM_ANY_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        644,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &union_(WASM_STRING_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1).type_,
                &WASM_ANY_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        645,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &union_(WASM_STRING_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                &WASM_ANY_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        646,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_REF.base.to_value_type(), WASM_FUNC_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewIter, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_VIEW_ITER.base.to_value_type(), WASM_STRING_REF.base.to_value_type(), module1)
                    .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf8, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_VIEW_WTF8.base.to_value_type(), WASM_STRING_REF.base.to_value_type(), module1)
                    .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        649,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf16, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_VIEW_WTF16.base.to_value_type(), WASM_STRING_REF.base.to_value_type(), module1)
                    .type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        650,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewIter, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_VIEW_ITER.base.to_value_type(), WASM_ANY_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf8, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_VIEW_WTF8.base.to_value_type(), WASM_ANY_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf16, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRING_VIEW_WTF16.base.to_value_type(), WASM_ANY_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_EQ_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmWaitqueueRef, kWasmNullWaitqueueRef, module1).type".as_ptr(),
                c"kWasmWaitqueueRef".as_ptr(),
                &union_(WASM_WAITQUEUE_REF.base.to_value_type(), WASM_NULL_WAITQUEUE_REF.base.to_value_type(), module1)
                    .type_,
                WASM_WAITQUEUE_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmWaitqueueRef, kRefAnyShared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_WAITQUEUE_REF.base.to_value_type(), ref_any_shared, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        656,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXTERN_REF.base.to_value_type(), WASM_EQ_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXTERN_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmI31Ref.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_EXTERN_REF.base.to_value_type(),
                    WASM_I31_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXTERN_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        661,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXTERN_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        662,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXTERN_REF.base.to_value_type(), WASM_FUNC_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        663,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_EXTERN_REF.base.to_value_type(), WASM_EQ_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        664,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_EXTERN_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_EXTERN_REF.base.to_value_type(), WASM_I31_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_EXTERN_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_EXTERN_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        668,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmExternRef, module1).type".as_ptr(),
                c"kWasmNullExternRef".as_ptr(),
                &intersection(WASM_NULL_EXTERN_REF.base.to_value_type(), WASM_EXTERN_REF.base.to_value_type(), module1)
                    .type_,
                WASM_NULL_EXTERN_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmExternRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    WASM_EXTERN_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        670,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_EQ_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_ANY_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        672,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmFuncRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_FUNC_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_NULL_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        674,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmNullExternRef".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_NULL_EXTERN_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        676,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString.AsNonNull(), kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.as_non_null().base.to_value_type(),
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        678,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmExternRef, module1).type".as_ptr(),
                c"kWasmRefNullExternString".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_REF_NULL_EXTERN_STRING_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmExternRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmRefNullExternString.AsNonNull()".as_ptr(),
                &intersection(
                    WASM_REF_NULL_EXTERN_STRING.base.to_value_type(),
                    WASM_EXTERN_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                &WASM_REF_NULL_EXTERN_STRING.as_non_null(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        682,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmWaitqueueRef, kWasmNullWaitqueueRef, module1).type".as_ptr(),
                c"kWasmNullWaitqueueRef".as_ptr(),
                &intersection(
                    WASM_WAITQUEUE_REF.base.to_value_type(),
                    WASM_NULL_WAITQUEUE_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_NULL_WAITQUEUE_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        683,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmWaitqueueRef, kRefAnyShared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_WAITQUEUE_REF.base.to_value_type(), ref_any_shared, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        684,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), WASM_EQ_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        686,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        687,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmI31Ref.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_FUNC_REF.base.to_value_type(),
                    WASM_I31_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        688,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        689,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        690,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), WASM_NULL_EXTERN_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_EQ_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        692,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        693,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_I31_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        694,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1)
                    .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        696,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmNullFuncRef".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), WASM_FUNC_REF.base.to_value_type(), module1)
                    .type_,
                WASM_NULL_FUNC_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        697,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmFuncRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    WASM_FUNC_REF.as_non_null().base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        698,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    WASM_NULL_EXTERN_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        699,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1).type_,
                WASM_STRUCT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        701,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmI31Ref".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), WASM_I31_REF.base.to_value_type(), module1).type_,
                WASM_I31_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        702,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_ARRAY_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        703,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        704,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), WASM_FUNC_REF.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        705,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), WASM_I31_REF.base.to_value_type(), module1).type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        706,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        707,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), WASM_NULL_REF.base.to_value_type(), module1).type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        708,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(WASM_I31_REF.base.to_value_type(), WASM_ARRAY_REF.base.to_value_type(), module1).type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        709,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref.AsNonNull(), kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_I31_REF.as_non_null().base.to_value_type(),
                    WASM_NULL_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        710,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef.AsNonNull(), kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_ARRAY_REF.as_non_null().base.to_value_type(),
                    WASM_NULL_REF.base.to_value_type(),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        711,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let struct_type = ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        let array_type = ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        let function_type = ref_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        // Abstract vs indexed types.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, function_type, module1).type".as_ptr(),
                c"kWasmFuncRef".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), function_type, module1).type_,
                WASM_FUNC_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        718,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        719,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_FUNC_REF.base.to_value_type(), array_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        720,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, function_type, module1).type".as_ptr(),
                c"function_type".as_ptr(),
                &intersection(WASM_FUNC_REF.base.to_value_type(), function_type, module1).type_,
                &raw const function_type,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        723,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmExnRef, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_EXN_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        725,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmExnRef, array_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_EXN_REF.base.to_value_type(), array_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        726,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmExnRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_EXN_REF.base.to_value_type(), function_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        727,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExnRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXN_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        728,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExnRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXN_REF.base.to_value_type(), array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmExnRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EXN_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        730,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, function_type, module1).type".as_ptr(),
                c"function_type.AsNullable()".as_ptr(),
                &union_(WASM_NULL_FUNC_REF.base.to_value_type(), function_type, module1).type_,
                &function_type.as_nullable(Nullability::Nullable),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        732,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_NULL_FUNC_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_NULL_FUNC_REF.base.to_value_type(), array_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        734,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        735,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, struct_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    struct_type.as_nullable(Nullability::Nullable),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        737,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, array_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    array_type.as_nullable(Nullability::Nullable),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        738,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_FUNC_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, function_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmNullFuncRef".as_ptr(),
                &intersection(
                    WASM_NULL_FUNC_REF.base.to_value_type(),
                    function_type.as_nullable(Nullability::Nullable),
                    module1,
                )
                .type_,
                WASM_NULL_FUNC_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        740,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, struct_type, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &union_(WASM_EQ_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_EQ_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        742,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, array_type, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &union_(WASM_EQ_REF.base.to_value_type(), array_type, module1).type_,
                WASM_EQ_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        743,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, struct_type, module1).type".as_ptr(),
                c"struct_type".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), struct_type, module1).type_,
                &raw const struct_type,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, array_type, module1).type".as_ptr(),
                c"array_type".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), array_type, module1).type_,
                &raw const array_type,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_EQ_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, struct_type, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_STRUCT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        748,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, array_type, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonI31()".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), array_type, module1).type_,
                &WASM_EQ_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        749,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), function_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, struct_type, module1).type".as_ptr(),
                c"struct_type".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), struct_type, module1).type_,
                &raw const struct_type,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        751,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        752,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        753,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref, struct_type, module1).type".as_ptr(),
                c"struct_type.AsNullable().AsCanBeI31()".as_ptr(),
                &union_(WASM_I31_REF.base.to_value_type(), struct_type, module1).type_,
                &struct_type.as_nullable(Nullability::Nullable).as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref, array_type, module1).type".as_ptr(),
                c"array_type.AsNullable().AsCanBeI31()".as_ptr(),
                &union_(WASM_I31_REF.base.to_value_type(), array_type, module1).type_,
                &array_type.as_nullable(Nullability::Nullable).as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        756,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_I31_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        757,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_I31_REF.base.to_value_type(), array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        758,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_I31_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        759,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, struct_type, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonI31()".as_ptr(),
                &union_(WASM_ARRAY_REF.base.to_value_type(), struct_type, module1).type_,
                &WASM_EQ_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        761,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, array_type, module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &union_(WASM_ARRAY_REF.base.to_value_type(), array_type, module1).type_,
                WASM_ARRAY_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        762,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_ARRAY_REF.base.to_value_type(), function_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        763,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_ARRAY_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        764,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef, array_type, module1).type".as_ptr(),
                c"array_type".as_ptr(),
                &intersection(WASM_ARRAY_REF.base.to_value_type(), array_type, module1).type_,
                &raw const array_type,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        765,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_ARRAY_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        766,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullRef, struct_type, module1).type".as_ptr(),
                c"struct_type.AsNullable()".as_ptr(),
                &union_(WASM_NULL_REF.base.to_value_type(), struct_type, module1).type_,
                &struct_type.as_nullable(Nullability::Nullable),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        768,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullRef, array_type, module1).type".as_ptr(),
                c"array_type.AsNullable()".as_ptr(),
                &union_(WASM_NULL_REF.base.to_value_type(), array_type, module1).type_,
                &array_type.as_nullable(Nullability::Nullable),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        769,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmNullRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(WASM_NULL_REF.base.to_value_type(), function_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        770,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_REF.base.to_value_type(), struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_REF.base.to_value_type(), array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        772,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(WASM_NULL_REF.base.to_value_type(), function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, struct_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(
                    WASM_NULL_REF.base.to_value_type(),
                    struct_type.as_nullable(Nullability::Nullable),
                    module1,
                )
                .type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        774,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, array_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &intersection(
                    WASM_NULL_REF.base.to_value_type(),
                    array_type.as_nullable(Nullability::Nullable),
                    module1,
                )
                .type_,
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        775,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, function_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    WASM_NULL_REF.base.to_value_type(),
                    function_type.as_nullable(Nullability::Nullable),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(struct_type, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &union_(struct_type, WASM_STRING_REF.base.to_value_type(), module1).type_,
                &WASM_ANY_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        778,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(array_type, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &union_(array_type, WASM_STRING_REF.base.to_value_type(), module1).type_,
                &WASM_ANY_REF.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        779,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(function_type, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(function_type, WASM_STRING_REF.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        780,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(struct_type, kWasmRefNullExternString, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(struct_type, WASM_REF_NULL_EXTERN_STRING.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        782,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(array_type, kWasmRefNullExternString, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(array_type, WASM_REF_NULL_EXTERN_STRING.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        783,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(function_type, kWasmRefNullExternString, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(function_type, WASM_REF_NULL_EXTERN_STRING.base.to_value_type(), module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        784,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Indexed types of different kinds.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(struct_type, array_type, module1).type".as_ptr(),
                c"kRefEq.AsNonI31()".as_ptr(),
                &union_(struct_type, array_type, module1).type_,
                &ref_eq.as_non_i31(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        787,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(struct_type, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(struct_type, array_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        788,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(struct_type, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(struct_type, function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(array_type, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(array_type, function_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        790,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Nullable vs. non-nullable.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(struct_type, struct_type.AsNullable(), module1).type".as_ptr(),
                c"struct_type.AsNullable()".as_ptr(),
                &union_(struct_type, struct_type.as_nullable(Nullability::Nullable), module1).type_,
                &struct_type.as_nullable(Nullability::Nullable),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        793,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(struct_type, struct_type.AsNullable(), module1).type".as_ptr(),
                c"struct_type".as_ptr(),
                &intersection(struct_type, struct_type.as_nullable(Nullability::Nullable), module1).type_,
                &raw const struct_type,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        794,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &union_(WASM_STRUCT_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1).type_,
                WASM_STRUCT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        795,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &intersection(WASM_STRUCT_REF.base.to_value_type(), WASM_STRUCT_REF.base.to_value_type(), module1)
                    .type_,
                WASM_STRUCT_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Concrete types of the same kind.
        // Subtyping relation.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refNullS(4), refS(1), module1).type".as_ptr(),
                c"refNullS(1)".as_ptr(),
                &union_(
                    ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &ref_null_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        800,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refNullS(4), refS(1), module1).type".as_ptr(),
                c"refS(4)".as_ptr(),
                &intersection(
                    ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &ref_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refNullS(1), refNullS(4), module1).type".as_ptr(),
                c"refNullS(4)".as_ptr(),
                &intersection(
                    ref_null_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &ref_null_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        802,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refS(0), refS(1), module1).type".as_ptr(),
                c"refS(1)".as_ptr(),
                &intersection(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refS(0).AsExact(), refS(1), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(refS(0), refS(1).AsExact(), module1).type".as_ptr(),
                c"refS(1).AsExact()".as_ptr(),
                &intersection(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                &ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        805,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refS(0).AsExact(), refS(1).AsExact(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Common ancestor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refS(4), refS(31), module1).type".as_ptr(),
                c"refS(1)".as_ptr(),
                &union_(
                    ref_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(31, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        808,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refS(4), refS(31), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_s(4, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(31, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        809,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // No common ancestor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refA(6), refNullA(2), module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &union_(
                    ref_a(6, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_ARRAY_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        811,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refA(6), refNullA(2), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_a(6, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refS(0), refS(17), module1).type".as_ptr(),
                c"kWasmStructRef.AsNonNull()".as_ptr(),
                &union_(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &WASM_STRUCT_REF.as_non_null(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refS(0), refS(17), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_s(17, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(refF(10), refNullF(11), module1).type".as_ptr(),
                c"kWasmFuncRef".as_ptr(),
                &union_(
                    ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_FUNC_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(refF(10), refNullF(11), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(
                    ref_f(10, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_null_f(11, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        816,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Shared types
        let struct_shared = ref_s(40, StrongAlias::<SharedFlagTag, bool>::from_move(true));
        let function_shared = ref_f(41, StrongAlias::<SharedFlagTag, bool>::from_move(true));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, struct_shared.AsNullable(), module1).type".as_ptr(),
                c"struct_shared.AsNullable()".as_ptr(),
                &union_(struct_shared, struct_shared.as_nullable(Nullability::Nullable), module1).type_,
                &struct_shared.as_nullable(Nullability::Nullable),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        821,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(struct_shared, struct_type, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        822,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, function_shared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(struct_shared, function_shared, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefI31Shared, module1).type".as_ptr(),
                c"struct_shared.AsCanBeI31()".as_ptr(),
                &union_(struct_shared, ref_i31_shared, module1).type_,
                &struct_shared.as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        824,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefAnyShared, module1).type".as_ptr(),
                c"kRefAnyShared".as_ptr(),
                &union_(struct_shared, ref_any_shared, module1).type_,
                &raw const ref_any_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefNoneShared, module1).type".as_ptr(),
                c"struct_shared".as_ptr(),
                &union_(struct_shared, ref_none_shared, module1).type_,
                &raw const struct_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        826,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefAny, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(struct_shared, ref_any, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, struct_shared.AsNullable(), module1).type".as_ptr(),
                c"struct_shared".as_ptr(),
                &intersection(struct_shared, struct_shared.as_nullable(Nullability::Nullable), module1).type_,
                &raw const struct_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        828,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(struct_shared, struct_type, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        829,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, function_shared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(struct_shared, function_shared, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        830,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared.AsNullable(), kRefNullI31Shared, module1).type".as_ptr(),
                c"kRefNullNoneShared".as_ptr(),
                &intersection(struct_shared.as_nullable(Nullability::Nullable), ref_null_i31_shared, module1).type_,
                &raw const ref_null_none_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        832,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, kRefAnyShared, module1).type".as_ptr(),
                c"struct_shared".as_ptr(),
                &intersection(struct_shared, ref_any_shared, module1).type_,
                &raw const struct_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared.AsNullable(), kRefNullNoneShared, module1).type".as_ptr(),
                c"kRefNullNoneShared".as_ptr(),
                &intersection(struct_shared.as_nullable(Nullability::Nullable), ref_null_none_shared, module1).type_,
                &raw const ref_null_none_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        835,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, kRefAny, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(struct_shared, ref_any, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        836,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefFuncShared, module1).type".as_ptr(),
                c"kRefFuncShared".as_ptr(),
                &union_(function_shared, ref_func_shared, module1).type_,
                &raw const ref_func_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        837,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefFunc, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(function_shared, ref_func, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        838,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefEqShared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(function_shared, ref_eq_shared, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        839,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefNoFuncShared, module1).type".as_ptr(),
                c"function_shared".as_ptr(),
                &union_(function_shared, ref_no_func_shared, module1).type_,
                &raw const function_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        840,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefNoExternShared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &union_(function_shared, ref_no_extern_shared, module1).type_,
                WASM_TOP_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        841,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefFuncShared, module1).type".as_ptr(),
                c"function_shared".as_ptr(),
                &intersection(function_shared, ref_func_shared, module1).type_,
                &raw const function_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        842,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefFunc, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(function_shared, ref_func, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        843,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefEqShared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(function_shared, ref_eq_shared, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(function_shared.AsNullable(), kRefNullNoFuncShared, module1).type".as_ptr(),
                c"kRefNullNoFuncShared".as_ptr(),
                &intersection(function_shared.as_nullable(Nullability::Nullable), ref_null_no_func_shared, module1)
                    .type_,
                &raw const ref_null_no_func_shared,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefNoExternShared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(function_shared, ref_no_extern_shared, module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        847,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Orthogonal can_be_i31 tests.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_I31_REF.base.base.can_be_i31()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        851,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmI31Ref.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_I31_REF.base.base.is_nullable()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        852,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmI31Ref.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_generic_kind(
                &raw mut gtest_ar,
                c"kWasmI31Ref.generic_kind()".as_ptr(),
                c"GenericKind::kI31".as_ptr(),
                &WASM_I31_REF.base.base.generic_kind(),
                &generic_kind::I31,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        853,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 7]>(
                    &raw mut gtest_ar,
                    c"kWasmI31Ref.name()".as_ptr(),
                    c"\"i31ref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const (*WASM_I31_REF_STATIC.p()).base.base);
                        t.live()
                    },
                    rt::literal(b"i31ref\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_I31_REF.base.base.is_uninhabited()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        855,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmI31Ref.is_uninhabited()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_REF_I31.base.base.can_be_i31()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        857,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefI31.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_REF_I31.base.base.is_nullable()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        858,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefI31.is_nullable()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_generic_kind(
                &raw mut gtest_ar,
                c"kWasmRefI31.generic_kind()".as_ptr(),
                c"GenericKind::kI31".as_ptr(),
                &WASM_REF_I31.base.base.generic_kind(),
                &generic_kind::I31,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        859,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 10]>(
                    &raw mut gtest_ar,
                    c"kWasmRefI31.name()".as_ptr(),
                    c"\"(ref i31)\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const (*WASM_REF_I31_STATIC.p()).base.base);
                        t.live()
                    },
                    rt::literal(b"(ref i31)\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        860,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_REF_I31.base.base.is_uninhabited()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        861,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefI31.is_uninhabited()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_EQ_REF.base.base.can_be_i31()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        863,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmEqRef.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_EQ_REF.base.base.is_nullable()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        864,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmEqRef.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_generic_kind(
                &raw mut gtest_ar,
                c"kWasmEqRef.generic_kind()".as_ptr(),
                c"GenericKind::kEq".as_ptr(),
                &WASM_EQ_REF.base.base.generic_kind(),
                &generic_kind::EQ,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        865,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 6]>(
                    &raw mut gtest_ar,
                    c"kWasmEqRef.name()".as_ptr(),
                    c"\"eqref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const (*WASM_EQ_REF_STATIC.p()).base.base);
                        t.live()
                    },
                    rt::literal(b"eqref\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        866,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_ANY_REF.base.base.can_be_i31()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        868,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmAnyRef.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_ANY_REF.base.base.is_nullable()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        869,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmAnyRef.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_generic_kind(
                &raw mut gtest_ar,
                c"kWasmAnyRef.generic_kind()".as_ptr(),
                c"GenericKind::kAny".as_ptr(),
                &WASM_ANY_REF.base.base.generic_kind(),
                &generic_kind::ANY,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 7]>(
                    &raw mut gtest_ar,
                    c"kWasmAnyRef.name()".as_ptr(),
                    c"\"anyref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const (*WASM_ANY_REF_STATIC.p()).base.base);
                        t.live()
                    },
                    rt::literal(b"anyref\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_NULL_REF.base.base.can_be_i31()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        873,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmNullRef.can_be_i31()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_NULL_REF.base.base.is_nullable()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        874,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmNullRef.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_generic_kind(
                &raw mut gtest_ar,
                c"kWasmNullRef.generic_kind()".as_ptr(),
                c"GenericKind::kNone".as_ptr(),
                &WASM_NULL_REF.base.base.generic_kind(),
                &generic_kind::NONE,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 8]>(
                    &raw mut gtest_ar,
                    c"kWasmNullRef.name()".as_ptr(),
                    c"\"nullref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const (*WASM_NULL_REF_STATIC.p()).base.base);
                        t.live()
                    },
                    rt::literal(b"nullref\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        876,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"ValueType{kWasmI31Ref.AsNonI31()}".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &ValueType { base: WASM_I31_REF.as_non_i31().base.base },
                WASM_NULL_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        877,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"ValueType{kWasmNullRef.AsCanBeI31()}".as_ptr(),
                c"kWasmI31Ref".as_ptr(),
                &ValueType { base: WASM_NULL_REF.as_can_be_i31(true).base.base },
                WASM_I31_REF_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        878,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_REF_NONE.base.base.can_be_i31()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        880,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefNone.can_be_i31()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_REF_NONE.base.base.is_nullable()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        881,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefNone.is_nullable()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(WASM_REF_NONE.base.base.is_uninhabited()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        882,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefNone.is_uninhabited()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"ValueType{kWasmRefI31.AsNonI31()}".as_ptr(),
                c"kWasmRefNone".as_ptr(),
                &ValueType { base: WASM_REF_I31.as_non_i31().base.base },
                WASM_REF_NONE_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        883,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"ValueType{kWasmRefNone.AsCanBeI31()}".as_ptr(),
                c"kWasmRefI31".as_ptr(),
                &ValueType { base: WASM_REF_NONE.as_can_be_i31(true).base.base },
                WASM_REF_I31_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        884,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Finer-grained union/intersection cases with can_be_i31:
        let struct_or_i31 = ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_can_be_i31(true);
        let array_or_i31 = ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_can_be_i31(true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 12]>(
                    &raw mut gtest_ar,
                    c"struct_or_i31.name()".as_ptr(),
                    c"\"(ref 0)|i31\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const struct_or_i31.base);
                        t.live()
                    },
                    rt::literal(b"(ref 0)|i31\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        889,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refS(0), kWasmRefI31, module1).type".as_ptr(),
                c"struct_or_i31".as_ptr(),
                &union_(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    WASM_REF_I31.base.to_value_type(),
                    module1,
                )
                .type_,
                &raw const struct_or_i31,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        890,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refS(0).AsExact(), kWasmRefI31, module1).type".as_ptr(),
                c"refS(0).AsExact().AsCanBeI31()".as_ptr(),
                &union_(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact),
                    WASM_REF_I31.base.to_value_type(),
                    module1,
                )
                .type_,
                &ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false))
                    .as_exact(Exactness::Exact)
                    .as_can_be_i31(true),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        891,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Union of struct and array is eq WITHOUT i31:
        let eq_no_i31 = WASM_EQ_REF.as_non_null().as_non_i31().base.to_value_type();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<basic_string<i8>, [i8; 15]>(
                    &raw mut gtest_ar,
                    c"eq_no_i31.name()".as_ptr(),
                    c"\"(ref eq)∖i31\"".as_ptr(),
                    {
                        ValueTypeBase::name(t.p(), &raw const eq_no_i31.base);
                        t.live()
                    },
                    c"(ref eq)∖i31".as_ptr() as *const [i8; 15],
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        895,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(refS(0), refA(2), module1).type".as_ptr(),
                c"eq_no_i31".as_ptr(),
                &union_(
                    ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
                    module1,
                )
                .type_,
                &raw const eq_no_i31,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        896,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_no_i31.base.can_be_i31()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        897,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eq_no_i31.can_be_i31()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(heap_types_unrelated(
                        eq_no_i31.heap_type(),
                        WASM_REF_I31.heap_type(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        899,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapTypesUnrelated(eq_no_i31.heap_type(), kWasmRefI31.heap_type(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(eq_no_i31, kWasmRefI31, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &intersection(eq_no_i31, WASM_REF_I31.base.to_value_type(), module1).type_,
                WASM_BOTTOM_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        900,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Union(eq_no_i31, kWasmRefI31, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonNull()".as_ptr(),
                &union_(eq_no_i31, WASM_REF_I31.base.to_value_type(), module1).type_,
                &WASM_EQ_REF.as_non_null(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        901,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Intersection of ($s0 | i31) and ($a2 | i31) is i31:
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, IndependentHeapType>(
                &raw mut gtest_ar,
                c"Intersection(struct_or_i31, array_or_i31, module1).type".as_ptr(),
                c"kWasmRefI31".as_ptr(),
                &intersection(struct_or_i31, array_or_i31, module1).type_,
                WASM_REF_I31_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        904,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(heap_types_unrelated(
                        struct_or_i31.heap_type(),
                        array_or_i31.heap_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        906,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapTypesUnrelated(struct_or_i31.heap_type(), array_or_i31.heap_type(), module1)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(heap_types_unrelated(
                        struct_or_i31.as_non_i31().heap_type(),
                        array_or_i31.as_non_i31().heap_type(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        909,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"HeapTypesUnrelated(struct_or_i31.AsNonI31().heap_type(), array_or_i31.AsNonI31().heap_type(), module1)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Subtyping and intersection with struct hierarchy ($1 <: $0):
        let s0 = ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        let s1 = ref_s(1, StrongAlias::<SharedFlagTag, bool>::from_move(false));
        let s0_i31 = s0.as_can_be_i31(true);
        let s1_i31 = s1.as_can_be_i31(true);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(s0, s0_i31, module1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s0_i31, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        s0, s0_i31, module1, module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s0_i31, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        WASM_REF_I31.base.to_value_type(),
                        s0_i31,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        917,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kWasmRefI31, s0_i31, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        WASM_REF_I31.base.to_value_type(),
                        s0_i31,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        917,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kWasmRefI31, s0_i31, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(s1_i31, s0_i31, module1)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        918,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0_i31, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        s1_i31, s0_i31, module1, module2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        918,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0_i31, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(s1_i31, s0, module1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        s1_i31, s0, module1, module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(s0, s1_i31, module1)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s1_i31, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        s0, s1_i31, module1, module2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s1_i31, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(heap_types_unrelated(
                        s1_i31.heap_type(),
                        s0.heap_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size: 47,
                            _of: std::marker::PhantomData,
                        },
                        922,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapTypesUnrelated(s1_i31.heap_type(), s0.heap_type(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Intersection(s1_i31, s0, module1).type".as_ptr(),
                c"s1".as_ptr(),
                &intersection(s1_i31, s0, module1).type_,
                &raw const s1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        923,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ValueType, ValueType>(
                &raw mut gtest_ar,
                c"Union(s1_i31, s0, module1).type".as_ptr(),
                c"s0_i31".as_ptr(),
                &union_(s1_i31, s0, module1).type_,
                &raw const s0_i31,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        924,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Generic test covering all kinds of always applicable rules (like
        // commutativity).
        rt::scoped!(VectorValueTypeAllocator, test_types = VectorValueTypeAllocator::new());
        VectorValueTypeAllocator::reserve(
            &raw mut test_types,
            rt::len(NUMERIC_TYPES.p()) + rt::len(REF_TYPES.p()) + 20,
        );
        VectorValueTypeAllocator::insert_with_last_ptr(
            &raw mut test_types,
            __wrap_iter::<*const ValueType>::from_ptr(VectorValueTypeAllocator::end(&raw mut test_types)),
            begin_const::<ValueType, 7>(NUMERIC_TYPES.p()),
            end_const::<ValueType, 7>(NUMERIC_TYPES.p()),
        );
        VectorValueTypeAllocator::insert_with_last_ptr(
            &raw mut test_types,
            __wrap_iter::<*const ValueType>::from_ptr(VectorValueTypeAllocator::end(&raw mut test_types)),
            begin_const::<ValueType, 35>(REF_TYPES.p()),
            end_const::<ValueType, 35>(REF_TYPES.p()),
        );
        VectorValueTypeAllocator::push_back_move_move(&raw mut test_types, WASM_BOTTOM.base.to_value_type());
        VectorValueTypeAllocator::push_back_move_move(&raw mut test_types, WASM_TOP.base.to_value_type());
        {
            rt::local!(t, [ValueType; 14]);
            *(t as *mut ValueType) = ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false));
            *(t as *mut ValueType).add(1) = ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false));
            *(t as *mut ValueType).add(2) =
                ref_null_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact);
            *(t as *mut ValueType).add(3) =
                ref_s(0, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact);
            *(t as *mut ValueType).add(4) = ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false));
            *(t as *mut ValueType).add(5) = ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false));
            *(t as *mut ValueType).add(6) =
                ref_null_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact);
            *(t as *mut ValueType).add(7) =
                ref_a(2, StrongAlias::<SharedFlagTag, bool>::from_move(false)).as_exact(Exactness::Exact);
            *(t as *mut ValueType).add(8) = WASM_STRUCT_REF.base.to_value_type();
            *(t as *mut ValueType).add(9) = WASM_STRUCT_REF.as_non_null().base.to_value_type();
            *(t as *mut ValueType).add(10) = WASM_ARRAY_REF.base.to_value_type();
            *(t as *mut ValueType).add(11) = WASM_ARRAY_REF.as_non_null().base.to_value_type();
            *(t as *mut ValueType).add(12) = WASM_STRING_REF.base.to_value_type();
            *(t as *mut ValueType).add(13) = WASM_REF_STRING.base.to_value_type();
            let range = initializer_list::<ValueType> { __begin: t as *const ValueType, __size: 14 };
            for base in rt::values(range.begin(), range.end()) {
                VectorValueTypeAllocator::push_back_move_move(&raw mut test_types, base.as_can_be_i31(true));
            }
        }
        {
            let mut t = rt::room!([ValueType; 4]);
            *(&raw mut t as *mut ValueType) = WASM_EQ_REF.base.to_value_type();
            *(&raw mut t as *mut ValueType).add(1) = WASM_EQ_REF.as_non_null().base.to_value_type();
            *(&raw mut t as *mut ValueType).add(2) = WASM_ANY_REF.base.to_value_type();
            *(&raw mut t as *mut ValueType).add(3) = WASM_ANY_REF.as_non_null().base.to_value_type();
            let range = initializer_list::<ValueType> { __begin: &raw mut t as *const ValueType, __size: 4 };
            for base in rt::values(range.begin(), range.end()) {
                VectorValueTypeAllocator::push_back_move_move(&raw mut test_types, base.as_non_i31());
            }
        }
        for type_a in rt::values(
            VectorValueTypeAllocator::begin(&raw mut test_types).__i,
            VectorValueTypeAllocator::end(&raw mut test_types).__i,
        ) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                    951,
                    {
                        add_str_move(t_2.p(), c"a = ".as_ptr(), {
                            ValueTypeBase::name(t.p(), &raw const type_a.base);
                            t.live()
                        });
                        t_2.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            // Neutral elements: kWasmTop wrt. intersection, kWasmBottom wrt. union.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ValueType, ValueType>(
                    &raw mut gtest_ar,
                    c"Intersection(type_a, kWasmTop, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &intersection(type_a, WASM_TOP.base.to_value_type(), module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            953,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ValueType, ValueType>(
                    &raw mut gtest_ar,
                    c"Union(type_a, kWasmBottom, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &union_(type_a, WASM_BOTTOM.base.to_value_type(), module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            954,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Absorbing element: kWasmTop wrt. union, kWasmBottom wrt. intersection.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ValueType, IndependentHeapType>(
                    &raw mut gtest_ar,
                    c"Union(type_a, kWasmTop, module1).type".as_ptr(),
                    c"kWasmTop".as_ptr(),
                    &union_(type_a, WASM_TOP.base.to_value_type(), module1).type_,
                    WASM_TOP_STATIC.p(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            956,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ValueType, IndependentHeapType>(
                    &raw mut gtest_ar,
                    c"Intersection(type_a, kWasmBottom, module1).type".as_ptr(),
                    c"kWasmBottom".as_ptr(),
                    &intersection(type_a, WASM_BOTTOM.base.to_value_type(), module1).type_,
                    WASM_BOTTOM_STATIC.p(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            957,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ValueType, ValueType>(
                    &raw mut gtest_ar,
                    c"Union(type_a, type_a, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &union_(type_a, type_a, module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            959,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<ValueType, ValueType>(
                    &raw mut gtest_ar,
                    c"Intersection(type_a, type_a, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &intersection(type_a, type_a, module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            960,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            for type_b in rt::values(
                VectorValueTypeAllocator::begin(&raw mut test_types).__i,
                VectorValueTypeAllocator::end(&raw mut test_types).__i,
            ) {
                rt::local!(gtest_trace_2, ScopedTrace);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    ScopedTrace::construct_string(
                        gtest_trace_2,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        963,
                        {
                            add_str_move(t_2.p(), c"b = ".as_ptr(), {
                                ValueTypeBase::name(t.p(), &raw const type_b.base);
                                t.live()
                            });
                            t_2.live()
                        },
                    );
                }
                let _gtest_trace_2 = rt::guard(gtest_trace_2);
                // There may not be any "cycles" in the type hierarchy.
                if is_subtype_of_value_type(type_a, type_b, module1) && !type_a.eq(type_b) {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                    type_b, type_a, module1
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    967,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsSubtypeOf(type_b, type_a, module1)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
                // The union of two types is always a super type of both types.
                let union_ab = union_(type_a, type_b, module1).type_;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                type_a, union_ab, module1
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                972,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(type_a, union_ab, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                type_b, union_ab, module1
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                973,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(type_b, union_ab, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                // The intersection of two types is always a subtype of both types.
                let intersection_ab = intersection(type_a, type_b, module1).type_;
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                intersection_ab,
                                type_a,
                                module1
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                977,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(intersection_ab, type_a, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                intersection_ab,
                                type_b,
                                module1
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size: 47,
                                    _of: std::marker::PhantomData,
                                },
                                978,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(intersection_ab, type_b, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                if type_a.base.is_ref() && type_b.base.is_ref() {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<bool, bool>(
                            &raw mut gtest_ar,
                            c"HeapTypesUnrelated(type_a.heap_type(), type_b.heap_type(), module1)".as_ptr(),
                            c"Intersection(type_a.AsNonNull(), type_b.AsNonNull(), module1) .type.is_uninhabited()"
                                .as_ptr(),
                            &heap_types_unrelated(type_a.heap_type(), type_b.heap_type(), module1),
                            &intersection(type_a.as_non_null(), type_b.as_non_null(), module1)
                                .type_
                                .base
                                .is_uninhabited(),
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    984,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
                // Test commutativity.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, ValueType>(
                        &raw mut gtest_ar,
                        c"union_ab".as_ptr(),
                        c"Union(type_b, type_a, module1).type".as_ptr(),
                        &raw const union_ab,
                        &union_(type_b, type_a, module1).type_,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                988,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<ValueType, ValueType>(
                        &raw mut gtest_ar,
                        c"intersection_ab".as_ptr(),
                        c"Intersection(type_b, type_a, module1).type".as_ptr(),
                        &raw const intersection_ab,
                        &intersection(type_b, type_a, module1).type_,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                989,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                // If the union of a and b is b, then a is a subtype of b, so the
                // intersection has to be a.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"union_ab == type_b".as_ptr(),
                        c"intersection_ab == type_a".as_ptr(),
                        &union_ab.eq(type_b),
                        &intersection_ab.eq(type_a),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                993,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<bool, bool>(
                        &raw mut gtest_ar,
                        c"union_ab == type_b".as_ptr(),
                        c"IsSubtypeOf(type_a, type_b, module1)".as_ptr(),
                        &union_ab.eq(type_b),
                        &is_subtype_of_value_type(type_a, type_b, module1),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                994,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                for type_c in rt::values(
                    VectorValueTypeAllocator::begin(&raw mut test_types).__i,
                    VectorValueTypeAllocator::end(&raw mut test_types).__i,
                ) {
                    rt::local!(gtest_trace_3, ScopedTrace);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        ScopedTrace::construct_string(
                            gtest_trace_3,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            997,
                            {
                                add_str_move(t_2.p(), c"c = ".as_ptr(), {
                                    ValueTypeBase::name(t.p(), &raw const type_c.base);
                                    t.live()
                                });
                                t_2.live()
                            },
                        );
                    }
                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                    // Test associativity.
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<ValueType, ValueType>(
                            &raw mut gtest_ar,
                            c"Union(type_a, Union(type_b, type_c, module1).type, module1).type".as_ptr(),
                            c"Union(union_ab, type_c, module1).type".as_ptr(),
                            &union_(type_a, union_(type_b, type_c, module1).type_, module1).type_,
                            &union_(union_ab, type_c, module1).type_,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    1001,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<ValueType, ValueType>(
                            &raw mut gtest_ar,
                            c"Intersection(type_a, Intersection(type_b, type_c, module1).type, module1) .type".as_ptr(),
                            c"Intersection(intersection_ab, type_c, module1).type".as_ptr(),
                            &intersection(type_a, intersection(type_b, type_c, module1).type_, module1).type_,
                            &intersection(intersection_ab, type_c, module1).type_,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    1006,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    // Test transitivity.
                    if is_subtype_of_value_type(type_a, type_b, module1)
                        && is_subtype_of_value_type(type_b, type_c, module1)
                    {
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                        type_a, type_c, module1
                                    )),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::NonFatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                            __size: 47,
                                            _of: std::marker::PhantomData,
                                        },
                                        1011,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"IsSubtypeOf(type_a, type_c, module1)".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                            }
                        }
                    }
                    // The Union(a, b) is the most specific supertype of a and b.
                    // Therefore there may not be any type c that is a supertype of a and b
                    // but not a supertype of their union.
                    if is_subtype_of_value_type(type_a, type_c, module1)
                        && is_subtype_of_value_type(type_b, type_c, module1)
                    {
                        {
                            rt::scoped!(
                                AssertionResultExpectation,
                                gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                                        union_ab, type_c, module1
                                    )),
                                    expected_result: true
                                }
                            );
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t, Message);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, AssertHelper);
                                    Message::construct(t.p());
                                    let a = t.live() as *const Message;
                                    AssertHelper::construct_string_view(
                                        t_3.p(),
                                        TestPartResultType::NonFatalFailure,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                            __size: 47,
                                            _of: std::marker::PhantomData,
                                        },
                                        1019,
                                        <basic_string<i8>>::to_string_view({
                                            get_bool_assertion_failure_message(
                                                t_2.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"IsSubtypeOf(union_ab, type_c, module1)".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_2.live()
                                        }),
                                    );
                                    AssertHelper::assign(t_3.live(), a);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSubtypingTestSubtypingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSubtypingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Subtyping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_wasm_subtyping_test(),
            SuiteApiResolver::<WasmSubtypingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<WasmSubtypingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrWasmSubtypingTestSubtypingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSubtypingTestSubtypingTest>>(
                    TestFactoryImplVtable::<WasmSubtypingTestSubtypingTest>::new_wasm_subtyping_test_subtyping_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static NUMERIC_TYPES: rt::Const<[ValueType; 7]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 13856 } },
    ValueType { base: ValueTypeBase { bit_field: 14368 } },
    ValueType { base: ValueTypeBase { bit_field: 14880 } },
]);

pub static REF_TYPES: rt::Const<[ValueType; 35]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 5189 } },
    ValueType { base: ValueTypeBase { bit_field: 8213 } },
    ValueType { base: ValueTypeBase { bit_field: 8837 } },
    ValueType { base: ValueTypeBase { bit_field: 9413 } },
    ValueType { base: ValueTypeBase { bit_field: 4629 } },
    ValueType { base: ValueTypeBase { bit_field: 5653 } },
    ValueType { base: ValueTypeBase { bit_field: 6149 } },
    ValueType { base: ValueTypeBase { bit_field: 3077 } },
    ValueType { base: ValueTypeBase { bit_field: 4613 } },
    ValueType { base: ValueTypeBase { bit_field: 3653 } },
    ValueType { base: ValueTypeBase { bit_field: 9733 } },
    ValueType { base: ValueTypeBase { bit_field: 11265 } },
    ValueType { base: ValueTypeBase { bit_field: 6661 } },
    ValueType { base: ValueTypeBase { bit_field: 2565 } },
    ValueType { base: ValueTypeBase { bit_field: 1541 } },
    ValueType { base: ValueTypeBase { bit_field: 7429 } },
    ValueType { base: ValueTypeBase { bit_field: 2309 } },
    ValueType { base: ValueTypeBase { bit_field: 7717 } },
    ValueType { base: ValueTypeBase { bit_field: 4133 } },
    ValueType { base: ValueTypeBase { bit_field: 135 } },
    ValueType { base: ValueTypeBase { bit_field: 131 } },
    ValueType { base: ValueTypeBase { bit_field: 143 } },
    ValueType { base: ValueTypeBase { bit_field: 139 } },
    ValueType { base: ValueTypeBase { bit_field: 1223 } },
    ValueType { base: ValueTypeBase { bit_field: 1219 } },
    ValueType { base: ValueTypeBase { bit_field: 1231 } },
    ValueType { base: ValueTypeBase { bit_field: 1227 } },
    ValueType { base: ValueTypeBase { bit_field: 5703 } },
    ValueType { base: ValueTypeBase { bit_field: 5699 } },
    ValueType { base: ValueTypeBase { bit_field: 5711 } },
    ValueType { base: ValueTypeBase { bit_field: 5707 } },
    ValueType { base: ValueTypeBase { bit_field: 22791 } },
    ValueType { base: ValueTypeBase { bit_field: 22787 } },
    ValueType { base: ValueTypeBase { bit_field: 22799 } },
    ValueType { base: ValueTypeBase { bit_field: 22795 } },
]);

impl WasmSubtypingTestSubtypingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSubtypingTest::construct(this as *mut WasmSubtypingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SUBTYPING_TEST_SUBTYPING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSubtypingTest::destroy(this as *mut WasmSubtypingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTestSubtypingTestVtable {
    pub destroy: unsafe fn(*mut WasmSubtypingTestSubtypingTest),
    pub delete: unsafe fn(*mut WasmSubtypingTestSubtypingTest),
    pub set_up: unsafe fn(*mut WasmSubtypingTestSubtypingTest),
    pub tear_down: unsafe fn(*mut WasmSubtypingTestSubtypingTest),
    pub test_body: unsafe fn(*mut WasmSubtypingTestSubtypingTest),
    pub setup: unsafe fn(*mut WasmSubtypingTestSubtypingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SUBTYPING_TEST_SUBTYPING_TEST_VTABLE: rt::Const<(rt::VTable<WasmSubtypingTestSubtypingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmSubtypingTestSubtypingTestVtable {
            destroy: WasmSubtypingTestSubtypingTest::destroy,
            delete: |p0| unsafe {
                WasmSubtypingTestSubtypingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmSubtypingTestSubtypingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
