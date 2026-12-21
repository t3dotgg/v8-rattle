// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/subtyping-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin, end};
use crate::lib::memory::{UniquePtrWasmSubtypingTestSubtypingTest, allocator, make_unique};
use crate::lib::string::{add_str, string};
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::wasm_subtyping;
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType};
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
    equivalent_types, equivalent_types_with_module2, heap_types_unrelated, is_subtype_of_value_type,
    is_subtype_of_value_type_with_super_module, valid_subtype_definition,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_subtyping_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false,
    expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTest {
    pub base: TestWithPlatform,
}

rt::derives!(WasmSubtypingTest, base: TestWithPlatform);

impl WasmSubtypingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_SUBTYPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmSubtypingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[inline]
pub unsafe fn ref_s(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Struct)
}

#[inline]
pub unsafe fn ref_a(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Array)
}

#[inline]
pub unsafe fn ref_f(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Function)
}

#[inline]
pub unsafe fn ref_c(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Cont)
}

#[inline]
pub unsafe fn ref_null_s(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Struct)
}

#[inline]
pub unsafe fn ref_null_a(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Array)
}

#[inline]
pub unsafe fn ref_null_f(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Function)
}

#[inline]
pub unsafe fn ref_null_c(index: u32, shared: SharedFlag) -> ValueType {
    ValueType::ref_null_module_type_index(ModuleTypeIndex { base: TypeIndex { index } }, shared, RefTypeKind::Cont)
}

pub unsafe fn mut_(type_: ValueType) -> pair<ValueType, bool> { pair::with_u1(type_, true) }

pub unsafe fn immut(type_: ValueType) -> pair<ValueType, bool> { pair::with_u1(type_, false) }

pub unsafe fn define_struct(
    module: Ptr<WasmModule>,
    fields: initializer_list<pair<ValueType, bool>>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: SharedFlag,
    in_singleton_rec_group: bool,
) {
    let builder = BuilderImpl::<StructType, ValueType, WasmModuleSignatureStorage>::new(
        module.signature_storage.p(),
        fields.size() as u32,
        false,
        is_shared,
    );
    for field in rt::values(fields.begin(), fields.end()) {
        builder.add_field(field.first, field.second, 0);
    }
    module.add_struct_type_for_testing(builder.build(ComputeOffsets::ComputeOffsets), supertype, is_final, is_shared);
    if in_singleton_rec_group {
        get_type_canonicalizer().add_recursive_singleton_group(module);
    }
}

pub unsafe fn define_array(
    module: Ptr<WasmModule>,
    mut element_type: pair<ValueType, bool>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    mut is_shared: SharedFlag,
    in_singleton_rec_group: bool,
) {
    module.add_array_type_for_testing(
        module.signature_storage.make_array_type(element_type.first.p(), element_type.second.p(), is_shared.p()),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        get_type_canonicalizer().add_recursive_singleton_group(module);
    }
}

pub unsafe fn define_signature(
    module: Ptr<WasmModule>,
    params: initializer_list<ValueType>,
    returns: initializer_list<ValueType>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: SharedFlag,
    in_singleton_rec_group: bool,
) {
    module.add_signature_for_testing(
        FunctionSig::build(module.signature_storage.p(), returns, params),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        get_type_canonicalizer().add_recursive_group_wasm_module(module, 1);
    }
}

pub unsafe fn define_cont(
    module: Ptr<WasmModule>,
    mut cont: ModuleTypeIndex,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: SharedFlag,
) {
    module.add_cont_type_for_testing(module.signature_storage.make(cont.p()), supertype, is_final, is_shared);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTestSubtypingTest {
    pub base: WasmSubtypingTest,
}

rt::derives!(WasmSubtypingTestSubtypingTest, base: WasmSubtypingTest);

impl WasmSubtypingTestSubtypingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(module1_ = WasmModule::construct());
        rt::object!(module2_ = WasmModule::construct());
        let module1 = module1_;
        let module2 = module2_;
        // Set up two identical modules.
        {
            let mut t = rt::room!([Ptr<WasmModule>; 2]);
            *t.p().cast::<Ptr<WasmModule>>().m() = module1;
            *t.p().cast::<Ptr<WasmModule>>().add(1).m() = module2;
            let range = initializer_list::<Ptr<WasmModule>>::of(t.p().raw());
            for module in rt::values(range.begin(), range.end()) {
                // Three mutually recursive types.
                // 0
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(ref_a(2, SharedFlag::new(false))),
                        immut(ref_null_a(2, SharedFlag::new(false))),
                    ]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 1
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(ref_a(2, SharedFlag::new(false))),
                        immut(ref_a(2, SharedFlag::new(false))),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 2
                define_array(
                    module,
                    immut(ref_s(0, SharedFlag::new(false))),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                get_type_canonicalizer().add_recursive_group_wasm_module(module, 3);
                // 3
                define_array(
                    module,
                    immut(ref_s(1, SharedFlag::new(false))),
                    ModuleTypeIndex { base: TypeIndex { index: 2 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 4
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(ref_a(2, SharedFlag::new(false))),
                        immut(ref_a(3, SharedFlag::new(false))),
                        immut(WASM_F64.to_value_type()),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 5
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(ref_null_a(2, SharedFlag::new(false))),
                        immut(ref_a(2, SharedFlag::new(false))),
                    ]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 6
                define_array(
                    module,
                    mut_(WASM_I32.to_value_type()),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 7
                define_array(
                    module,
                    immut(WASM_I32.to_value_type()),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 8
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(8, SharedFlag::new(false))),
                    ]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 9
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(8, SharedFlag::new(false))),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 8 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 10
                define_signature(
                    module,
                    initializer_list::new(),
                    initializer_list::new(),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 11
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 12
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type(), WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 13
                define_signature(
                    module,
                    initializer_list::of(&[ref_s(1, SharedFlag::new(false))]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 14
                define_signature(
                    module,
                    initializer_list::of(&[ref_s(0, SharedFlag::new(false))]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    ModuleTypeIndex { base: TypeIndex { index: 13 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 15
                define_signature(
                    module,
                    initializer_list::of(&[ref_s(0, SharedFlag::new(false))]),
                    initializer_list::of(&[ref_s(0, SharedFlag::new(false))]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 16
                define_signature(
                    module,
                    initializer_list::of(&[ref_s(0, SharedFlag::new(false))]),
                    initializer_list::of(&[ref_s(4, SharedFlag::new(false))]),
                    ModuleTypeIndex { base: TypeIndex { index: 15 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 17
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(17, SharedFlag::new(false))),
                    ]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // Rec. group.
                // 18
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(17, SharedFlag::new(false))),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 19
                define_array(
                    module,
                    mut_(ref_null_f(21, SharedFlag::new(false))),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 20
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 21
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    ModuleTypeIndex { base: TypeIndex { index: 20 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                get_type_canonicalizer().add_recursive_group_wasm_module(module, 4);
                // Identical rec. group.
                // 22
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(17, SharedFlag::new(false))),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 23
                define_array(
                    module,
                    mut_(ref_null_f(25, SharedFlag::new(false))),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 24
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 25
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    ModuleTypeIndex { base: TypeIndex { index: 24 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                get_type_canonicalizer().add_recursive_group_wasm_module(module, 4);
                // Nonidentical rec. group: the last function extends a type outside the
                // recursive group.
                // 26
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(17, SharedFlag::new(false))),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 27
                define_array(
                    module,
                    mut_(ref_null_f(29, SharedFlag::new(false))),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 28
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 29
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    ModuleTypeIndex { base: TypeIndex { index: 20 } },
                    false,
                    SharedFlag::new(false),
                    false,
                );
                get_type_canonicalizer().add_recursive_group_wasm_module(module, 4);
                // 30
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(WASM_I32.to_value_type()),
                        immut(ref_null_s(18, SharedFlag::new(false))),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 18 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 31
                define_struct(
                    module,
                    initializer_list::of(&[
                        mut_(ref_a(2, SharedFlag::new(false))),
                        immut(ref_null_a(2, SharedFlag::new(false))),
                        immut(WASM_S128.to_value_type()),
                    ]),
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // Final types
                // 32
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type())]),
                    NO_SUPER_TYPE,
                    true,
                    SharedFlag::new(false),
                    true,
                );
                // 33
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type()), mut_(WASM_I64.to_value_type())]),
                    ModuleTypeIndex { base: TypeIndex { index: 32 } },
                    true,
                    SharedFlag::new(false),
                    true,
                );
                // 34
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type())]),
                    NO_SUPER_TYPE,
                    true,
                    SharedFlag::new(false),
                    true,
                );
                // 35
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type())]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // Shared types.
                // 36
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type())]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 37
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type()), mut_(WASM_I64.to_value_type())]),
                    ModuleTypeIndex { base: TypeIndex { index: 36 } },
                    false,
                    SharedFlag::new(false),
                    true,
                );
                // 38
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type())]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(true),
                    true,
                );
                // 39
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type()), mut_(WASM_I64.to_value_type())]),
                    ModuleTypeIndex { base: TypeIndex { index: 38 } },
                    false,
                    SharedFlag::new(true),
                    true,
                );
                // 40
                define_struct(
                    module,
                    initializer_list::of(&[mut_(WASM_I32.to_value_type())]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(true),
                    true,
                );
                // 41
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(true),
                    true,
                );
                // Continuation types (switching group)
                // 42
                define_signature(
                    module,
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    initializer_list::of(&[ref_null_c(45, SharedFlag::new(false))]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 43
                define_signature(
                    module,
                    initializer_list::of(&[ref_null_c(44, SharedFlag::new(false))]),
                    initializer_list::of(&[WASM_I32.to_value_type()]),
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                    false,
                );
                // 44
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 42 } },
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                );
                // 45
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 43 } },
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                );
                get_type_canonicalizer().add_recursive_group_wasm_module(module, 4);
                // Continuation types, functions outside the group
                // 46
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 42 } },
                    NO_SUPER_TYPE,
                    false,
                    SharedFlag::new(false),
                );
                // 47
                define_cont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 43 } },
                    ModuleTypeIndex { base: TypeIndex { index: 45 } },
                    false,
                    SharedFlag::new(false),
                );
                get_type_canonicalizer().add_recursive_group_wasm_module(module, 2);
            }
        }
        // Value types are unrelated, except if they are equal.
        for subtype in rt::values_in(NUMERIC_TYPES.p()) {
            for supertype in rt::values_in(NUMERIC_TYPES.p()) {
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(subtype, supertype, module1)".p(), c"subtype == supertype".p(), Ptr::to(&mut is_subtype_of_value_type(subtype, supertype, module1)), Ptr::to(&mut subtype.eq(supertype))));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                                298,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(subtype, supertype, module1, module2)".p(), c"subtype == supertype".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(subtype, supertype, module1, module2)), Ptr::to(&mut subtype.eq(supertype))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            298,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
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
                    if !gtest_are_.to_bool() {
                        rt::object!(t = Message::construct());
                        let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"IsSubtypeOf(value_type, ref_type, module1)".p(),
                                c"true".p(),
                                c"false".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::NonFatalFailure,
                                a,
                                305,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(t);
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
                    if !gtest_are_.to_bool() {
                        rt::object!(t = Message::construct());
                        let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"IsSubtypeOf(value_type, ref_type, module1, module2)".p(),
                                c"true".p(),
                                c"false".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::NonFatalFailure,
                                a,
                                305,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(t);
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
                    if !gtest_are_.to_bool() {
                        rt::object!(t = Message::construct());
                        let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                        rt::object!(
                            string,
                            t_2 = get_bool_assertion_failure_message(
                                gtest_are_.assertion_result.p(),
                                c"IsSubtypeOf(ref_type, value_type, module1)".p(),
                                c"true".p(),
                                c"false".p()
                            )
                        );
                        rt::object!(
                            t_3 = AssertHelper::construct_string_view(
                                TestPartResultType::NonFatalFailure,
                                a,
                                306,
                                t_2.to_basic_string_view()
                            )
                        );
                        t_3.assign(t);
                    }
                }
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                            ref_type, value_type, module1, module2
                        )),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(ref_type, value_type, module1, module2)".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            306,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
        }
        for ref_type in rt::values_in(REF_TYPES.p()) {
            let inexact_ref_type = ref_type.as_exact(Exactness::AnySubtype);
            let is_defined_func = inexact_ref_type.eq(ref_null_f(11, SharedFlag::new(false)))
                || inexact_ref_type.eq(ref_f(11, SharedFlag::new(false)));
            let is_defined_struct = inexact_ref_type.eq(ref_null_s(0, SharedFlag::new(false)))
                || inexact_ref_type.eq(ref_s(0, SharedFlag::new(false)));
            let is_defined_array = inexact_ref_type.eq(ref_null_a(2, SharedFlag::new(false)))
                || inexact_ref_type.eq(ref_a(2, SharedFlag::new(false)));
            let is_defined_cont = inexact_ref_type.eq(ref_null_c(44, SharedFlag::new(false)))
                || inexact_ref_type.eq(ref_c(44, SharedFlag::new(false)));
            let is_extern = WASM_EXTERN_REF.eq(ref_type)
                || WASM_NULL_EXTERN_REF.eq(ref_type)
                || WASM_REF_NULL_EXTERN_STRING.eq(ref_type);
            let is_any_func = WASM_FUNC_REF.eq(ref_type) || WASM_NULL_FUNC_REF.eq(ref_type) || is_defined_func;
            let is_string_view = WASM_STRING_VIEW_ITER.eq(ref_type)
                || WASM_STRING_VIEW_WTF8.eq(ref_type)
                || WASM_STRING_VIEW_WTF16.eq(ref_type);
            let is_any_cont = WASM_CONT_REF.eq(ref_type) || WASM_NULL_CONT_REF.eq(ref_type) || is_defined_cont;
            let is_exn = WASM_EXN_REF.eq(ref_type) || WASM_NULL_EXN_REF.eq(ref_type);
            let is_waitqueue = WASM_WAITQUEUE_REF.eq(ref_type) || WASM_NULL_WAITQUEUE_REF.eq(ref_type);
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::object!(string, t = ref_type.name());
                rt::object!(string, t_2 = add_str(c"ref_type: ".p(), t));
                gtest_trace.construct_string(c"../../test/unittests/wasm/subtyping-unittest.cc".p(), 335, t_2);
            }
            let _gtest_trace = rt::guard(gtest_trace);
            // Concrete reference types, i31ref, structref and arrayref are subtypes
            // of eqref, externref/funcref/anyref/exnref/functions are not.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmEqRef, module1)".p(), c"ref_type != kWasmAnyRef && !is_any_func && !is_extern && !is_string_view && ref_type != kWasmStringRef && !is_exn && !is_any_cont && !is_waitqueue".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_EQ_REF.to_value_type(), module1)), Ptr::to(&mut (!WASM_ANY_REF.eq(ref_type) && !is_any_func && !is_extern && !is_string_view && !WASM_STRING_REF.eq(ref_type) && !is_exn && !is_any_cont && !is_waitqueue))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            341,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmEqRef, module1, module2)".p(), c"ref_type != kWasmAnyRef && !is_any_func && !is_extern && !is_string_view && ref_type != kWasmStringRef && !is_exn && !is_any_cont && !is_waitqueue".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_EQ_REF.to_value_type(), module1, module2)), Ptr::to(&mut (!WASM_ANY_REF.eq(ref_type) && !is_any_func && !is_extern && !is_string_view && !WASM_STRING_REF.eq(ref_type) && !is_exn && !is_any_cont && !is_waitqueue))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            341,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Struct types are subtypes of structref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmStructRef, module1)".p(), c"ref_type == kWasmStructRef || ref_type == kWasmNullRef || is_defined_struct".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_STRUCT_REF.to_value_type(), module1)), Ptr::to(&mut (WASM_STRUCT_REF.eq(ref_type) || WASM_NULL_REF.eq(ref_type) || is_defined_struct))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            345,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmStructRef, module1, module2)".p(), c"ref_type == kWasmStructRef || ref_type == kWasmNullRef || is_defined_struct".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_STRUCT_REF.to_value_type(), module1, module2)), Ptr::to(&mut (WASM_STRUCT_REF.eq(ref_type) || WASM_NULL_REF.eq(ref_type) || is_defined_struct))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            345,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Array types are subtypes of arrayref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmArrayRef, module1)".p(), c"ref_type == kWasmArrayRef || ref_type == kWasmNullRef || is_defined_array".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_ARRAY_REF.to_value_type(), module1)), Ptr::to(&mut (WASM_ARRAY_REF.eq(ref_type) || WASM_NULL_REF.eq(ref_type) || is_defined_array))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            349,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmArrayRef, module1, module2)".p(), c"ref_type == kWasmArrayRef || ref_type == kWasmNullRef || is_defined_array".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_ARRAY_REF.to_value_type(), module1, module2)), Ptr::to(&mut (WASM_ARRAY_REF.eq(ref_type) || WASM_NULL_REF.eq(ref_type) || is_defined_array))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            349,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Functions are subtypes of funcref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmFuncRef, module1)".p(), c"is_any_func".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_FUNC_REF.to_value_type(), module1)), is_any_func.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            351,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmFuncRef, module1, module2)".p(), c"is_any_func".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_FUNC_REF.to_value_type(), module1, module2)), is_any_func.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            351,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(ref_type, ref_type, module1)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            353,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(ref_type, ref_type, module1, module2)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            353,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            // Each non-func, non-extern, non-exn, non-waitqueue, non-string-view,
            // non-cont reference type is a subtype of anyref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmAnyRef, module1)".p(), c"!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_ANY_REF.to_value_type(), module1)), Ptr::to(&mut (!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            358,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmAnyRef, module1, module2)".p(), c"!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_ANY_REF.to_value_type(), module1, module2)), Ptr::to(&mut (!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            358,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only anyref is a supertype of anyref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(kWasmAnyRef, ref_type, module1)".p(), c"ref_type == kWasmAnyRef".p(), Ptr::to(&mut is_subtype_of_value_type(WASM_ANY_REF.to_value_type(), ref_type, module1)), Ptr::to(&mut WASM_ANY_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            360,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(kWasmAnyRef, ref_type, module1, module2)".p(), c"ref_type == kWasmAnyRef".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(WASM_ANY_REF.to_value_type(), ref_type, module1, module2)), Ptr::to(&mut WASM_ANY_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            360,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only externref and nullexternref are subtypes of externref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmExternRef, module1)".p(), c"is_extern".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_EXTERN_REF.to_value_type(), module1)), is_extern.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            362,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmExternRef, module1, module2)".p(), c"is_extern".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_EXTERN_REF.to_value_type(), module1, module2)), is_extern.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            362,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only nullexternref is a subtype of nullexternref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullExternRef, module1)".p(), c"ref_type == kWasmNullExternRef".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_NULL_EXTERN_REF.to_value_type(), module1)), Ptr::to(&mut WASM_NULL_EXTERN_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            364,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullExternRef, module1, module2)".p(), c"ref_type == kWasmNullExternRef".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_NULL_EXTERN_REF.to_value_type(), module1, module2)), Ptr::to(&mut WASM_NULL_EXTERN_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            364,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Each nullable non-func, non-extern reference type is a supertype of
            // nullref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(kWasmNullRef, ref_type, module1)".p(), c"ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue".p(), Ptr::to(&mut is_subtype_of_value_type(WASM_NULL_REF.to_value_type(), ref_type, module1)), Ptr::to(&mut (ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            369,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(kWasmNullRef, ref_type, module1, module2)".p(), c"ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(WASM_NULL_REF.to_value_type(), ref_type, module1, module2)), Ptr::to(&mut (ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            369,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only nullref is a subtype of nullref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullRef, module1)".p(), c"ref_type == kWasmNullRef".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_NULL_REF.to_value_type(), module1)), Ptr::to(&mut WASM_NULL_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            371,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullRef, module1, module2)".p(), c"ref_type == kWasmNullRef".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_NULL_REF.to_value_type(), module1, module2)), Ptr::to(&mut WASM_NULL_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            371,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only nullable funcs are supertypes of nofunc.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(kWasmNullFuncRef, ref_type, module1)".p(), c"ref_type.is_nullable() && is_any_func".p(), Ptr::to(&mut is_subtype_of_value_type(WASM_NULL_FUNC_REF.to_value_type(), ref_type, module1)), Ptr::to(&mut (ref_type.is_nullable() && is_any_func))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            374,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(kWasmNullFuncRef, ref_type, module1, module2)".p(), c"ref_type.is_nullable() && is_any_func".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(WASM_NULL_FUNC_REF.to_value_type(), ref_type, module1, module2)), Ptr::to(&mut (ref_type.is_nullable() && is_any_func))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            374,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only nullfuncref is a subtype of nullfuncref.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullFuncRef, module1)".p(), c"ref_type == kWasmNullFuncRef".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_NULL_FUNC_REF.to_value_type(), module1)), Ptr::to(&mut WASM_NULL_FUNC_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            376,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullFuncRef, module1, module2)".p(), c"ref_type == kWasmNullFuncRef".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_NULL_FUNC_REF.to_value_type(), module1, module2)), Ptr::to(&mut WASM_NULL_FUNC_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            376,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only waitqueue and nullwaitqueue are subtypes of waitqueue.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmWaitqueueRef, module1)".p(), c"is_waitqueue".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_WAITQUEUE_REF.to_value_type(), module1)), is_waitqueue.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            378,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmWaitqueueRef, module1, module2)".p(), c"is_waitqueue".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_WAITQUEUE_REF.to_value_type(), module1, module2)), is_waitqueue.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            378,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Only nullwaitqueue is a subtype of nullwaitqueue.
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullWaitqueueRef, module1)".p(), c"ref_type == kWasmNullWaitqueueRef".p(), Ptr::to(&mut is_subtype_of_value_type(ref_type, WASM_NULL_WAITQUEUE_REF.to_value_type(), module1)), Ptr::to(&mut WASM_NULL_WAITQUEUE_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            381,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(ref_type, kWasmNullWaitqueueRef, module1, module2)".p(), c"ref_type == kWasmNullWaitqueueRef".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(ref_type, WASM_NULL_WAITQUEUE_REF.to_value_type(), module1, module2)), Ptr::to(&mut WASM_NULL_WAITQUEUE_REF.eq(ref_type))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            381,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            // Make sure symmetric relations are symmetric.
            for ref_type2 in rt::values_in(REF_TYPES.p()) {
                if ref_type.eq(ref_type2) {
                    expect_true!(
                        equivalent_types_with_module2(ref_type, ref_type2, module2, module1),
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        c"EquivalentTypes(ref_type, ref_type2, module2, module1)",
                        386
                    );
                    expect_true!(
                        gtest_are_,
                        equivalent_types_with_module2(ref_type2, ref_type, module1, module2),
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        c"EquivalentTypes(ref_type2, ref_type, module1, module2)",
                        387
                    );
                } else {
                    expect_false!(
                        equivalent_types_with_module2(ref_type, ref_type2, module2, module1),
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        c"EquivalentTypes(ref_type, ref_type2, module2, module1)",
                        389
                    );
                    expect_false!(
                        gtest_are_,
                        equivalent_types_with_module2(ref_type2, ref_type, module1, module2),
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        c"EquivalentTypes(ref_type2, ref_type, module1, module2)",
                        390
                    );
                }
            }
        }
        // The rest of ref. types are unrelated.
        {
            let mut t = rt::room!([IndependentHeapType; 4]);
            *t.p().cast::<IndependentHeapType>().m() = WASM_FUNC_REF;
            *t.p().cast::<IndependentHeapType>().add(1).m() = WASM_I31_REF;
            *t.p().cast::<IndependentHeapType>().add(2).m() = WASM_ARRAY_REF;
            *t.p().cast::<IndependentHeapType>().add(3).m() = WASM_EXN_REF;
            let range = initializer_list::<IndependentHeapType>::of(t.p().raw());
            for at_8 in rt::each(range.begin(), range.end()) {
                let type_1 = at_8.to_value_type();
                let mut t_2 = rt::room!([IndependentHeapType; 4]);
                *t_2.p().cast::<IndependentHeapType>().m() = WASM_FUNC_REF;
                *t_2.p().cast::<IndependentHeapType>().add(1).m() = WASM_I31_REF;
                *t_2.p().cast::<IndependentHeapType>().add(2).m() = WASM_ARRAY_REF;
                *t_2.p().cast::<IndependentHeapType>().add(3).m() = WASM_EXN_REF;
                let range_2 = initializer_list::<IndependentHeapType>::of(t_2.p().raw());
                for at_9 in rt::each(range_2.begin(), range_2.end()) {
                    let type_2 = at_9.to_value_type();
                    {
                        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(type_1, type_2, module1)".p(), c"type_1 == type_2".p(), Ptr::to(&mut is_subtype_of_value_type(type_1, type_2, module1)), Ptr::to(&mut type_1.eq(type_2))));
                        if !gtest_ar.to_bool() {
                            rt::object!(t_3 = Message::construct());
                            rt::object!(
                                t_4 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                                    400,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_4.assign(t_3);
                        }
                    }
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"IsSubtypeOf(type_1, type_2, module1, module2)".p(), c"type_1 == type_2".p(), Ptr::to(&mut is_subtype_of_value_type_with_super_module(type_1, type_2, module1, module2)), Ptr::to(&mut type_1.eq(type_2))));
                    if !gtest_ar.to_bool() {
                        rt::object!(t_3 = Message::construct());
                        rt::object!(
                            t_4 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                                400,
                                gtest_ar.failure_message()
                            )
                        );
                        t_4.assign(t_3);
                    }
                }
            }
        }
        // Unrelated refs are unrelated.
        not_valid_subtype!(
            ref_s(0, SharedFlag::new(false)),
            ref_a(2, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refS(0).ref_index(), refA(2).ref_index(), module1)",
            405
        );
        not_valid_subtype!(
            ref_null_a(3, SharedFlag::new(false)),
            ref_null_s(1, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refNullA(3).ref_index(), refNullS(1).ref_index(), module1)",
            406
        );
        // ref is a subtype of ref null for the same struct/array.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(0, SharedFlag::new(false)).ref_index(),
                        ref_null_s(0, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refS(0).ref_index(), refNullS(0).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        408,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(0, SharedFlag::new(false)),
                        ref_null_s(0, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(0), refNullS(0), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        408,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(0, SharedFlag::new(false)),
                        ref_null_s(0, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(0), refNullS(0), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        408,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_a(2, SharedFlag::new(false)).ref_index(),
                        ref_null_a(2, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refA(2).ref_index(), refNullA(2).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        409,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_a(2, SharedFlag::new(false)),
                        ref_null_a(2, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refA(2), refNullA(2), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        409,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_a(2, SharedFlag::new(false)),
                        ref_null_a(2, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refA(2), refNullA(2), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        409,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // ref null is not a subtype of ref for the same struct/array.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_s(0, SharedFlag::new(false)),
                        ref_s(0, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullS(0), refS(0), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        411,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_s(0, SharedFlag::new(false)),
                        ref_s(0, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullS(0), refS(0), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        411,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_a(2, SharedFlag::new(false)),
                        ref_a(2, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullA(2), refA(2), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        412,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_a(2, SharedFlag::new(false)),
                        ref_a(2, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullA(2), refA(2), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        412,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // ref is a subtype of ref null if the same is true for the underlying
        // structs/arrays.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_a(3, SharedFlag::new(false)).ref_index(),
                        ref_null_a(2, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refA(3).ref_index(), refNullA(2).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        415,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_a(3, SharedFlag::new(false)),
                        ref_null_a(2, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refA(3), refNullA(2), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        415,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_a(3, SharedFlag::new(false)),
                        ref_null_a(2, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refA(3), refNullA(2), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        415,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Prefix subtyping for structs.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_null_s(4, SharedFlag::new(false)).ref_index(),
                        ref_null_s(0, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refNullS(4).ref_index(), refNullS(0).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        417,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_s(4, SharedFlag::new(false)),
                        ref_null_s(0, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullS(4), refNullS(0), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        417,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_s(4, SharedFlag::new(false)),
                        ref_null_s(0, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullS(4), refNullS(0), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        417,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Mutable fields are invariant.
        not_valid_subtype!(
            ref_s(0, SharedFlag::new(false)),
            ref_s(5, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refS(0).ref_index(), refS(5).ref_index(), module1)",
            419
        );
        // Immutable fields are covariant.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(1, SharedFlag::new(false)).ref_index(),
                        ref_s(0, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refS(1).ref_index(), refS(0).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        421,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(1, SharedFlag::new(false)),
                        ref_s(0, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(1), refS(0), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        421,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(1, SharedFlag::new(false)),
                        ref_s(0, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(1), refS(0), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        421,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Prefix subtyping + immutable field covariance for structs.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_null_s(4, SharedFlag::new(false)).ref_index(),
                        ref_null_s(1, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refNullS(4).ref_index(), refNullS(1).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        423,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_s(4, SharedFlag::new(false)),
                        ref_null_s(1, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullS(4), refNullS(1), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        423,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_s(4, SharedFlag::new(false)),
                        ref_null_s(1, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refNullS(4), refNullS(1), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        423,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // No subtyping between mutable/immutable fields.
        not_valid_subtype!(
            ref_a(7, SharedFlag::new(false)),
            ref_a(6, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refA(7).ref_index(), refA(6).ref_index(), module1)",
            425
        );
        not_valid_subtype!(
            ref_a(6, SharedFlag::new(false)),
            ref_a(7, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refA(6).ref_index(), refA(7).ref_index(), module1)",
            426
        );
        // Recursive types.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(9, SharedFlag::new(false)).ref_index(),
                        ref_s(8, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refS(9).ref_index(), refS(8).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        428,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(9, SharedFlag::new(false)),
                        ref_s(8, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(9), refS(8), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        428,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(9, SharedFlag::new(false)),
                        ref_s(8, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(9), refS(8), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        428,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Function subtyping;
        // Unrelated function types are unrelated.
        not_valid_subtype!(
            ref_f(10, SharedFlag::new(false)),
            ref_f(11, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refF(10).ref_index(), refF(11).ref_index(), module1)",
            432
        );
        // Function type with different parameter counts are unrelated.
        not_valid_subtype!(
            ref_f(12, SharedFlag::new(false)),
            ref_f(11, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refF(12).ref_index(), refF(11).ref_index(), module1)",
            434
        );
        // Parameter contravariance holds.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(14, SharedFlag::new(false)).ref_index(),
                        ref_f(13, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refF(14).ref_index(), refF(13).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        436,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(14, SharedFlag::new(false)),
                        ref_f(13, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(14), refF(13), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        436,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(14, SharedFlag::new(false)),
                        ref_f(13, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(14), refF(13), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        436,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Return type covariance holds.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(16, SharedFlag::new(false)).ref_index(),
                        ref_f(15, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refF(16).ref_index(), refF(15).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        438,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(16, SharedFlag::new(false)),
                        ref_f(15, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(16), refF(15), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        438,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(16, SharedFlag::new(false)),
                        ref_f(15, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(16), refF(15), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        438,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Identical types are subtype-related.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(10, SharedFlag::new(false)).ref_index(),
                        ref_f(10, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refF(10).ref_index(), refF(10).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        440,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(10, SharedFlag::new(false)),
                        ref_f(10, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(10), refF(10), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        440,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(10, SharedFlag::new(false)),
                        ref_f(10, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(10), refF(10), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        440,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_f(11, SharedFlag::new(false)).ref_index(),
                        ref_f(11, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refF(11).ref_index(), refF(11).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        441,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(11, SharedFlag::new(false)),
                        ref_f(11, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(11), refF(11), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        441,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(11, SharedFlag::new(false)),
                        ref_f(11, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(11), refF(11), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        441,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Continuation subtyping:
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_c(44, SharedFlag::new(false)).ref_index(),
                        ref_c(44, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refC(44).ref_index(), refC(44).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        444,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_c(44, SharedFlag::new(false)),
                        ref_c(44, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refC(44), refC(44), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        444,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_c(44, SharedFlag::new(false)),
                        ref_c(44, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refC(44), refC(44), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        444,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        not_valid_subtype!(
            ref_c(44, SharedFlag::new(false)),
            ref_c(45, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refC(44).ref_index(), refC(45).ref_index(), module1)",
            445
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_c(45, SharedFlag::new(false)).ref_index(),
                        ref_c(45, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refC(45).ref_index(), refC(45).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        446,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_c(45, SharedFlag::new(false)),
                        ref_c(45, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refC(45), refC(45), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        446,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_c(45, SharedFlag::new(false)),
                        ref_c(45, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refC(45), refC(45), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        446,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        not_valid_subtype!(
            ref_c(45, SharedFlag::new(false)),
            ref_c(44, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refC(45).ref_index(), refC(44).ref_index(), module1)",
            447
        );
        intersection!(
            ref_f(11, SharedFlag::new(false)),
            ref_c(44, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refF(11), refC(44), module1).type",
            c"kWasmBottom",
            449
        );
        intersection!(
            ref_null_c(44, SharedFlag::new(false)),
            ref_null_c(45, SharedFlag::new(false)),
            WASM_NULL_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refNullC(44), refNullC(45), module1).type",
            c"kWasmNullContRef",
            451
        );
        intersection!(
            ref_null_c(44, SharedFlag::new(false)),
            WASM_CONT_REF.to_value_type(),
            Ptr::to(&mut ref_null_c(44, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Intersection(refNullC(44), kWasmContRef, module1).type",
            c"refNullC(44)",
            452
        );
        intersection!(
            ref_c(44, SharedFlag::new(false)),
            WASM_CONT_REF.to_value_type(),
            Ptr::to(&mut ref_c(44, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Intersection(refC(44), kWasmContRef, module1).type",
            c"refC(44)",
            453
        );
        intersection!(
            ref_c(44, SharedFlag::new(false)),
            ref_c(45, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refC(44), refC(45), module1).type",
            c"kWasmBottom",
            454
        );
        intersection!(
            ref_null_c(44, SharedFlag::new(false)),
            WASM_NULL_CONT_REF.to_value_type(),
            WASM_NULL_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refNullC(44), kWasmNullContRef, module1).type",
            c"kWasmNullContRef",
            455
        );
        intersection!(
            WASM_CONT_REF.to_value_type(),
            WASM_NULL_CONT_REF.to_value_type(),
            WASM_NULL_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmContRef, kWasmNullContRef, module1).type",
            c"kWasmNullContRef",
            456
        );
        union_!(
            WASM_NULL_CONT_REF.to_value_type(),
            WASM_CONT_REF.to_value_type(),
            WASM_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmNullContRef, kWasmContRef, module1).type",
            c"kWasmContRef",
            458
        );
        union_!(
            ref_null_c(44, SharedFlag::new(false)),
            WASM_CONT_REF.to_value_type(),
            WASM_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(refNullC(44), kWasmContRef, module1).type",
            c"kWasmContRef",
            459
        );
        union_!(
            ref_c(44, SharedFlag::new(false)),
            WASM_CONT_REF.to_value_type(),
            WASM_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(refC(44), kWasmContRef, module1).type",
            c"kWasmContRef",
            460
        );
        union_!(
            ref_null_c(44, SharedFlag::new(false)),
            ref_null_c(45, SharedFlag::new(false)),
            WASM_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(refNullC(44), refNullC(45), module1).type",
            c"kWasmContRef",
            461
        );
        union_!(
            ref_c(44, SharedFlag::new(false)),
            ref_c(45, SharedFlag::new(false)),
            Ptr::to(&mut WASM_CONT_REF.as_non_null()),
            module1,
            IndependentHeapType,
            c"Union(refC(44), refC(45), module1).type",
            c"kWasmContRef.AsNonNull()",
            462
        );
        union_!(
            ref_null_c(44, SharedFlag::new(false)),
            WASM_NULL_CONT_REF.to_value_type(),
            Ptr::to(&mut ref_null_c(44, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Union(refNullC(44), kWasmNullContRef, module1).type",
            c"refNullC(44)",
            463
        );
        union_!(
            WASM_CONT_REF.to_value_type(),
            WASM_NULL_CONT_REF.to_value_type(),
            WASM_CONT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmContRef, kWasmNullContRef, module1).type",
            c"kWasmContRef",
            464
        );
        // Canonicalization tests.

        // Groups should only be canonicalized to identical groups.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(18, SharedFlag::new(false)),
                        ref_null_s(22, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(18), refNullS(22), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        469,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(18, SharedFlag::new(false)),
                        ref_null_s(22, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(18), refNullS(22), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        469,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_a(19, SharedFlag::new(false)),
                        ref_null_a(23, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullA(19), refNullA(23), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        470,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_a(19, SharedFlag::new(false)),
                        ref_null_a(23, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullA(19), refNullA(23), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        470,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(20, SharedFlag::new(false)),
                        ref_null_f(24, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(20), refNullF(24), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        471,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(20, SharedFlag::new(false)),
                        ref_null_f(24, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(20), refNullF(24), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        471,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(21, SharedFlag::new(false)),
                        ref_null_f(25, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(21), refNullF(25), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        472,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(21, SharedFlag::new(false)),
                        ref_null_f(25, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(21), refNullF(25), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        472,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(18, SharedFlag::new(false)),
                        ref_null_s(26, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(18), refNullS(26), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(18, SharedFlag::new(false)),
                        ref_null_s(26, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(18), refNullS(26), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_a(19, SharedFlag::new(false)),
                        ref_null_a(27, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullA(19), refNullA(27), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        475,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_a(19, SharedFlag::new(false)),
                        ref_null_a(27, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullA(19), refNullA(27), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        475,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(20, SharedFlag::new(false)),
                        ref_null_f(28, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(20), refNullF(28), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        476,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(20, SharedFlag::new(false)),
                        ref_null_f(28, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(20), refNullF(28), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        476,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_f(21, SharedFlag::new(false)),
                        ref_null_f(29, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(21), refNullF(29), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        477,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_f(21, SharedFlag::new(false)),
                        ref_null_f(29, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullF(21), refNullF(29), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        477,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // A type should not be canonicalized to an identical one with a different
        // group structure.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(18, SharedFlag::new(false)),
                        ref_null_s(17, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(18), refNullS(17), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        481,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(18, SharedFlag::new(false)),
                        ref_null_s(17, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(18), refNullS(17), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        481,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // A subtype should also be subtype of an equivalent type.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(30, SharedFlag::new(false)).ref_index(),
                        ref_s(18, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refS(30).ref_index(), refS(18).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        484,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(30, SharedFlag::new(false)),
                        ref_s(18, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(30), refS(18), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        484,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(30, SharedFlag::new(false)),
                        ref_s(18, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(30), refS(18), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        484,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(30, SharedFlag::new(false)).ref_index(),
                        ref_s(22, SharedFlag::new(false)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"ValidSubtypeDefinition(refS(30).ref_index(), refS(22).ref_index(), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        485,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(30, SharedFlag::new(false)),
                        ref_s(22, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(30), refS(22), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        485,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(30, SharedFlag::new(false)),
                        ref_s(22, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(30), refS(22), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        485,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(30, SharedFlag::new(false)),
                        ref_s(26, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(30), refS(26), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        486,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(30, SharedFlag::new(false)),
                        ref_s(26, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(30), refS(26), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        486,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Final types

        // A type is not a valid subtype of a final type.
        not_valid_subtype!(
            ref_s(33, SharedFlag::new(false)),
            ref_s(32, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refS(33).ref_index(), refS(32).ref_index(), module1)",
            491
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(32, SharedFlag::new(false)),
                        ref_null_s(34, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(32), refNullS(34), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        492,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(32, SharedFlag::new(false)),
                        ref_null_s(34, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(32), refNullS(34), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        492,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // A final and a non-final type are distinct.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(32, SharedFlag::new(false)),
                        ref_null_s(35, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(32), refNullS(35), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        494,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(32, SharedFlag::new(false)),
                        ref_null_s(35, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(32), refNullS(35), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        494,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Shared types */
        // A shared type can be a subtype of a shared type.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(valid_subtype_definition(
                        ref_s(39, SharedFlag::new(true)).ref_index(),
                        ref_s(38, SharedFlag::new(true)).ref_index(),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"ValidSubtypeDefinition(refS(39, SharedFlag{true}).ref_index(), refS(38, SharedFlag{true}).ref_index(), module1)".p(), c"false".p(), c"true".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        498,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(39, SharedFlag::new(true)),
                        ref_s(38, SharedFlag::new(true)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(39, SharedFlag{true}), refS(38, SharedFlag{true}), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        498,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(39, SharedFlag::new(true)),
                        ref_s(38, SharedFlag::new(true)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(39, SharedFlag{true}), refS(38, SharedFlag{true}), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        498,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // A shared type is not a valid subtype of a non-shared type and vice versa.
        not_valid_subtype!(
            ref_s(39, SharedFlag::new(true)),
            ref_s(36, SharedFlag::new(false)),
            module1,
            c"ValidSubtypeDefinition(refS(39, SharedFlag{true}).ref_index(), refS(36).ref_index(), module1)",
            500
        );
        not_valid_subtype!(
            ref_s(37, SharedFlag::new(false)),
            ref_s(38, SharedFlag::new(true)),
            module1,
            c"ValidSubtypeDefinition(refS(37).ref_index(), refS(38, SharedFlag{true}).ref_index(), module1)",
            501
        );
        // Two shared types are identical. A shared and non-shared type are
        // distinct.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(38, SharedFlag::new(false)),
                        ref_null_s(40, SharedFlag::new(false)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(38), refNullS(40), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        504,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(38, SharedFlag::new(false)),
                        ref_null_s(40, SharedFlag::new(false)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(38), refNullS(40), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        504,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types(
                        ref_null_s(36, SharedFlag::new(false)),
                        ref_null_s(38, SharedFlag::new(true)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"EquivalentTypes(refNullS(36, SharedFlag{false}), refNullS(38, SharedFlag{true}), module1)"
                            .p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        505,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(equivalent_types_with_module2(
                        ref_null_s(36, SharedFlag::new(false)),
                        ref_null_s(38, SharedFlag::new(true)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"EquivalentTypes(refNullS(36, SharedFlag{false}), refNullS(38, SharedFlag{true}), module1, module2)".p(), c"true".p(), c"false".p()));
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        505,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Abstract types.
        let gen_: Option<unsafe fn(GenericKind, u8, u8) -> ValueType> = Some(ValueType::generic_plain);
        let ref_any = WASM_ANY_REF.as_non_null().to_value_type();
        let ref_any_shared: ValueType =
            rt::known(gen_)(generic_kind::ANY, Nullability::NonNullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_eq = WASM_EQ_REF.as_non_null().to_value_type();
        let ref_eq_shared: ValueType =
            rt::known(gen_)(generic_kind::EQ, Nullability::NonNullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_i31_shared: ValueType =
            rt::known(gen_)(generic_kind::I31, Nullability::NonNullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_struct_shared: ValueType = rt::known(gen_)(
            generic_kind::STRUCT,
            Nullability::NonNullable as u8,
            rt::same_bytes(SharedFlag::new(true)),
        );
        let ref_array_shared: ValueType =
            rt::known(gen_)(generic_kind::ARRAY, Nullability::NonNullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_none_shared: ValueType =
            rt::known(gen_)(generic_kind::NONE, Nullability::NonNullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_func = WASM_FUNC_REF.as_non_null().to_value_type();
        let ref_func_shared: ValueType =
            rt::known(gen_)(generic_kind::FUNC, Nullability::NonNullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_no_func_shared: ValueType = rt::known(gen_)(
            generic_kind::NO_FUNC,
            Nullability::NonNullable as u8,
            rt::same_bytes(SharedFlag::new(true)),
        );
        let ref_no_extern_shared: ValueType = rt::known(gen_)(
            generic_kind::NO_EXTERN,
            Nullability::NonNullable as u8,
            rt::same_bytes(SharedFlag::new(true)),
        );
        let ref_null_func_shared: ValueType =
            rt::known(gen_)(generic_kind::FUNC, Nullability::Nullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_null_eq_shared: ValueType =
            rt::known(gen_)(generic_kind::EQ, Nullability::Nullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_null_extern_shared: ValueType =
            rt::known(gen_)(generic_kind::EXTERN, Nullability::Nullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_null_none_shared: ValueType =
            rt::known(gen_)(generic_kind::NONE, Nullability::Nullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_null_no_func_shared: ValueType =
            rt::known(gen_)(generic_kind::NO_FUNC, Nullability::Nullable as u8, rt::same_bytes(SharedFlag::new(true)));
        let ref_null_i31_shared: ValueType =
            rt::known(gen_)(generic_kind::I31, Nullability::Nullable as u8, rt::same_bytes(SharedFlag::new(true)));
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefEqShared, kRefAnyShared, module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        530,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefEqShared, kRefAnyShared, module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        530,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefEqShared, kRefAny, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        531,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefEqShared, kRefAny, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        531,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefEq, kRefAnyShared, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        532,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefEq, kRefAnyShared, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        532,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefFuncShared, kRefAnyShared, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        533,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefFuncShared, kRefAnyShared, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        533,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoneShared, kRefNullI31Shared, module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        534,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoneShared, kRefNullI31Shared, module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        534,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoFuncShared, kRefNullFuncShared, module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        535,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoFuncShared, kRefNullFuncShared, module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        535,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(40, SharedFlag::new(true)),
                        ref_null_eq_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullEqShared, module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        536,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(40, SharedFlag::new(true)),
                        ref_null_eq_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullEqShared, module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        536,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_none_shared,
                        ref_null_s(40, SharedFlag::new(true)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoneShared, refNullS(40, SharedFlag{true}), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        537,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_none_shared,
                        ref_null_s(40, SharedFlag::new(true)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoneShared, refNullS(40, SharedFlag{true}), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        537,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(40, SharedFlag::new(true)),
                        WASM_EQ_REF.to_value_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(40, SharedFlag{true}), kWasmEqRef, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        538,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(40, SharedFlag::new(true)),
                        WASM_EQ_REF.to_value_type(),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(40, SharedFlag{true}), kWasmEqRef, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        538,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(40, SharedFlag::new(true)),
                        ref_null_extern_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullExternShared, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        539,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(40, SharedFlag::new(true)),
                        ref_null_extern_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullExternShared, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        539,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(41, SharedFlag::new(true)),
                        ref_null_func_shared,
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(41, SharedFlag{true}), kRefNullFuncShared, module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        540,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(41, SharedFlag::new(true)),
                        ref_null_func_shared,
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(41, SharedFlag{true}), kRefNullFuncShared, module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        540,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_no_func_shared,
                        ref_null_f(41, SharedFlag::new(true)),
                        module1
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoFuncShared, refNullF(41, SharedFlag{true}), module1)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        541,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_no_func_shared,
                        ref_null_f(41, SharedFlag::new(true)),
                        module1,
                        module2
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoFuncShared, refNullF(41, SharedFlag{true}), module1, module2)".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        541,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_null_no_func_shared,
                        ref_f(41, SharedFlag::new(true)),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoFuncShared, refF(41, SharedFlag{true}), module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        542,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_null_no_func_shared,
                        ref_f(41, SharedFlag::new(true)),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(kRefNullNoFuncShared, refF(41, SharedFlag{true}), module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        542,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(41, SharedFlag::new(true)),
                        WASM_SHARED_ANY_REF.to_value_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmSharedAnyRef, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        543,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(41, SharedFlag::new(true)),
                        WASM_SHARED_ANY_REF.to_value_type(),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmSharedAnyRef, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        543,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(41, SharedFlag::new(true)),
                        WASM_FUNC_REF.to_value_type(),
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmFuncRef, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        544,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(41, SharedFlag::new(true)),
                        WASM_FUNC_REF.to_value_type(),
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmFuncRef, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        544,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_s(0, SharedFlag::new(false)),
                        ref_struct_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(0), kRefStructShared, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        545,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_s(0, SharedFlag::new(false)),
                        ref_struct_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refS(0), kRefStructShared, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        545,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_a(2, SharedFlag::new(false)),
                        ref_array_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refA(2), kRefArrayShared, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        546,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_a(2, SharedFlag::new(false)),
                        ref_array_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refA(2), kRefArrayShared, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        546,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                        ref_f(10, SharedFlag::new(false)),
                        ref_func_shared,
                        module1
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(10), kRefFuncShared, module1)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        547,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                        ref_f(10, SharedFlag::new(false)),
                        ref_func_shared,
                        module1,
                        module2
                    )),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"IsSubtypeOf(refF(10), kRefFuncShared, module1, module2)".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        547,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Unions and intersections.

        // Distinct numeric types are unrelated.
        for type1 in rt::values_in(NUMERIC_TYPES.p()) {
            for type2 in rt::values_in(NUMERIC_TYPES.p()) {
                union_!(
                    type1,
                    type2,
                    Ptr::to(&mut if type1.eq(type2) { type1 } else { WASM_TOP.to_value_type() }),
                    module1,
                    ValueType,
                    c"Union(type1, type2, module1).type",
                    c"(type1 == type2 ? type1 : kWasmTop)",
                    554
                );
                intersection_2!(
                    gtest_ar,
                    type1,
                    type2,
                    Ptr::to(&mut if type1.eq(type2) { type1 } else { WASM_BOTTOM.to_value_type() }),
                    module1,
                    ValueType,
                    c"Intersection(type1, type2, module1).type",
                    c"(type1 == type2 ? type1 : kWasmBottom)",
                    555
                );
            }
        }
        // Numeric and reference types are unrelated.
        for type1 in rt::values_in(NUMERIC_TYPES.p()) {
            for type2 in rt::values_in(REF_TYPES.p()) {
                union_!(
                    type1,
                    type2,
                    WASM_TOP_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Union(type1, type2, module1).type",
                    c"kWasmTop",
                    561
                );
                intersection_2!(
                    gtest_ar,
                    type1,
                    type2,
                    WASM_BOTTOM_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Intersection(type1, type2, module1).type",
                    c"kWasmBottom",
                    562
                );
            }
        }
        // Reference type vs. itself and anyref.
        for type_ in rt::values_in(REF_TYPES.p()) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::object!(string, t = type_.name());
                gtest_trace.construct_string(c"../../test/unittests/wasm/subtyping-unittest.cc".p(), 568, t);
            }
            let _gtest_trace = rt::guard(gtest_trace);
            let inexact_type = type_.as_exact(Exactness::AnySubtype);
            if WASM_STRING_VIEW_ITER.eq(type_) || WASM_STRING_VIEW_WTF8.eq(type_) || WASM_STRING_VIEW_WTF16.eq(type_) {
                // String views aren't subtypes of any nor supertypes of null.
                intersection!(
                    type_,
                    WASM_ANY_REF.to_value_type(),
                    WASM_BOTTOM_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Intersection(type, kWasmAnyRef, module1).type",
                    c"kWasmBottom",
                    573
                );
                intersection_2!(
                    gtest_ar,
                    type_,
                    WASM_NULL_REF.to_value_type(),
                    WASM_BOTTOM_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Intersection(type, kWasmNullRef, module1).type",
                    c"kWasmBottom",
                    574
                );
            } else if WASM_FUNC_REF.eq(type_)
                || WASM_NULL_FUNC_REF.eq(type_)
                || inexact_type.eq(ref_f(11, SharedFlag::new(false)))
                || inexact_type.eq(ref_null_f(11, SharedFlag::new(false)))
                || WASM_EXTERN_REF.eq(type_)
                || WASM_NULL_EXTERN_REF.eq(type_)
                || WASM_REF_NULL_EXTERN_STRING.eq(type_)
                || WASM_CONT_REF.eq(type_)
                || WASM_NULL_CONT_REF.eq(type_)
                || WASM_EXN_REF.eq(type_)
                || WASM_NULL_EXN_REF.eq(type_)
                || WASM_WAITQUEUE_REF.eq(type_)
                || WASM_NULL_WAITQUEUE_REF.eq(type_)
                || inexact_type.eq(ref_null_c(44, SharedFlag::new(false)))
                || inexact_type.eq(ref_c(44, SharedFlag::new(false)))
            {
                // func, cont and extern types don't share the same type hierarchy as
                // anyref.
                union_!(
                    type_,
                    WASM_ANY_REF.to_value_type(),
                    WASM_TOP_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Union(type, kWasmAnyRef, module1).type",
                    c"kWasmTop",
                    586
                );
                intersection_2!(
                    gtest_ar,
                    type_,
                    WASM_ANY_REF.to_value_type(),
                    WASM_BOTTOM_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Intersection(type, kWasmAnyRef, module1).type",
                    c"kWasmBottom",
                    587
                );
            } else {
                union_!(
                    WASM_ANY_REF.to_value_type(),
                    type_,
                    WASM_ANY_REF_STATIC.p(),
                    module1,
                    IndependentHeapType,
                    c"Union(kWasmAnyRef, type, module1).type",
                    c"kWasmAnyRef",
                    589
                );
                intersection!(
                    WASM_ANY_REF.to_value_type(),
                    type_,
                    type_.p(),
                    module1,
                    ValueType,
                    c"Intersection(kWasmAnyRef, type, module1).type",
                    c"type",
                    590
                );
                union_!(
                    WASM_ANY_REF.as_non_null().to_value_type(),
                    type_,
                    Ptr::to(&mut if type_.is_nullable() { WASM_ANY_REF } else { WASM_ANY_REF.as_non_null() }),
                    module1,
                    IndependentHeapType,
                    c"Union(kWasmAnyRef.AsNonNull(), type, module1).type",
                    c"type.is_nullable() ? kWasmAnyRef : kWasmAnyRef.AsNonNull()",
                    592
                );
                intersection_2!(
                    gtest_ar,
                    WASM_ANY_REF.as_non_null().to_value_type(),
                    type_,
                    Ptr::to(&mut if !WASM_NULL_REF.eq(type_) {
                        type_.as_non_null()
                    } else {
                        WASM_BOTTOM.to_value_type()
                    }),
                    module1,
                    ValueType,
                    c"Intersection(kWasmAnyRef.AsNonNull(), type, module1).type",
                    c"type != kWasmNullRef ? type.AsNonNull() : kWasmBottom",
                    594
                );
            }
        }
        // Exact and inexact versions of the same type
        union_!(
            ref_f(11, SharedFlag::new(false)),
            ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_f(11, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Union(refF(11), refF(11).AsExact(), module1).type",
            c"refF(11)",
            599
        );
        intersection!(
            ref_f(11, SharedFlag::new(false)),
            ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact)),
            module1,
            ValueType,
            c"Intersection(refF(11), refF(11).AsExact(), module1).type",
            c"refF(11).AsExact()",
            600
        );
        union_!(
            ref_null_s(0, SharedFlag::new(false)),
            ref_null_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_null_s(0, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Union(refNullS(0), refNullS(0).AsExact(), module1).type",
            c"refNullS(0)",
            601
        );
        intersection!(
            ref_null_s(0, SharedFlag::new(false)),
            ref_null_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_null_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact)),
            module1,
            ValueType,
            c"Intersection(refNullS(0), refNullS(0).AsExact(), module1).type",
            c"refNullS(0).AsExact()",
            602
        );
        union_!(
            WASM_NULL_FUNC_REF.to_value_type(),
            ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_null_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact)),
            module1,
            ValueType,
            c"Union(kWasmNullFuncRef, refF(11).AsExact(), module1).type",
            c"refNullF(11).AsExact()",
            603
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, refF(11).AsExact(), module1).type",
            c"kWasmBottom",
            604
        );
        union_!(
            ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            ref_null_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_null_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact)),
            module1,
            ValueType,
            c"Union(refF(11).AsExact(), refNullF(11).AsExact(), module1).type",
            c"refNullF(11).AsExact()",
            605
        );
        intersection!(
            ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            ref_null_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_f(11, SharedFlag::new(false)).as_exact(Exactness::Exact)),
            module1,
            ValueType,
            c"Intersection(refF(11).AsExact(), refNullF(11).AsExact(), module1).type",
            c"refF(11).AsExact()",
            606
        );
        // Abstract types vs abstract types.
        union_!(
            WASM_EQ_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_EQ_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmEqRef, kWasmStructRef, module1).type",
            c"kWasmEqRef",
            609
        );
        union_!(
            WASM_EQ_REF.to_value_type(),
            WASM_I31_REF.to_value_type(),
            WASM_EQ_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmEqRef, kWasmI31Ref, module1).type",
            c"kWasmEqRef",
            610
        );
        union_!(
            WASM_EQ_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_EQ_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmEqRef, kWasmArrayRef, module1).type",
            c"kWasmEqRef",
            611
        );
        union_!(
            WASM_EQ_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_EQ_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmEqRef, kWasmNullRef, module1).type",
            c"kWasmEqRef",
            612
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_I31_REF.to_value_type(),
            Ptr::to(&mut WASM_STRUCT_REF.as_can_be_i31(true)),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, kWasmI31Ref, module1).type",
            c"kWasmStructRef.AsCanBeI31()",
            613
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            Ptr::to(&mut WASM_EQ_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, kWasmArrayRef, module1).type",
            c"kWasmEqRef.AsNonI31()",
            614
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_STRUCT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, kWasmNullRef, module1).type",
            c"kWasmStructRef",
            615
        );
        union_!(
            WASM_I31_REF.as_non_null().to_value_type(),
            WASM_ARRAY_REF.as_non_null().to_value_type(),
            Ptr::to(&mut WASM_ARRAY_REF.as_non_null().as_can_be_i31(true)),
            module1,
            IndependentHeapType,
            c"Union(kWasmI31Ref.AsNonNull(), kWasmArrayRef.AsNonNull(), module1).type",
            c"kWasmArrayRef.AsNonNull().AsCanBeI31()",
            617
        );
        union_!(
            WASM_I31_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_I31_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmI31Ref, kWasmNullRef, module1).type",
            c"kWasmI31Ref",
            618
        );
        union_!(
            WASM_ARRAY_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_ARRAY_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmArrayRef, kWasmNullRef, module1).type",
            c"kWasmArrayRef",
            619
        );
        union_!(
            WASM_STRUCT_REF.as_non_null().to_value_type(),
            WASM_I31_REF.as_non_null().to_value_type(),
            Ptr::to(&mut WASM_STRUCT_REF.as_non_null().as_can_be_i31(true)),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef.AsNonNull(), kWasmI31Ref.AsNonNull(), module1).type",
            c"kWasmStructRef.AsNonNull().AsCanBeI31()",
            621
        );
        union_!(
            WASM_I31_REF.as_non_null().to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            Ptr::to(&mut WASM_ARRAY_REF.as_can_be_i31(true)),
            module1,
            IndependentHeapType,
            c"Union(kWasmI31Ref.AsNonNull(), kWasmArrayRef, module1).type",
            c"kWasmArrayRef.AsCanBeI31()",
            622
        );
        union_!(
            WASM_ANY_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_ANY_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmAnyRef, kWasmNullRef, module1).type",
            c"kWasmAnyRef",
            623
        );
        union_!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_EXTERN_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmExternRef, kWasmNullExternRef, module1).type",
            c"kWasmExternRef",
            624
        );
        union_!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_REF_NULL_EXTERN_STRING_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString, kWasmNullExternRef, module1).type",
            c"kWasmRefNullExternString",
            625
        );
        union_!(
            WASM_REF_NULL_EXTERN_STRING.as_non_null().to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_REF_NULL_EXTERN_STRING_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString.AsNonNull(), kWasmNullExternRef, module1).type",
            c"kWasmRefNullExternString",
            627
        );
        union_!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
            WASM_EXTERN_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString, kWasmExternRef, module1).type",
            c"kWasmExternRef",
            628
        );
        union_!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString, kWasmAnyRef, module1).type",
            c"kWasmTop",
            629
        );
        union_!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_FUNC_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString, kWasmFuncRef, module1).type",
            c"kWasmTop",
            630
        );
        // Imported strings and stringref represent the same values. Still, they are
        // in different type hierarchies and therefore incompatible (e.g. due to
        // different null representation).
        // (There is no interoperability between stringref and imported strings as
        // they are competing proposals.)
        union_!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_STRING_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString, kWasmStringRef, module1).type",
            c"kWasmTop",
            636
        );
        union_!(
            WASM_REF_NULL_EXTERN_STRING.as_non_null().to_value_type(),
            WASM_STRING_REF.as_non_null().to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmRefNullExternString.AsNonNull(), kWasmStringRef.AsNonNull(), module1).type",
            c"kWasmTop",
            638
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_FUNC_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, kWasmNullFuncRef, module1).type",
            c"kWasmFuncRef",
            639
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, kWasmStructRef, module1).type",
            c"kWasmTop",
            640
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, kWasmArrayRef, module1).type",
            c"kWasmTop",
            641
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, kWasmAnyRef, module1).type",
            c"kWasmTop",
            642
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, kWasmEqRef, module1).type",
            c"kWasmTop",
            643
        );
        union_!(
            WASM_STRING_REF.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_ANY_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringRef, kWasmAnyRef, module1).type",
            c"kWasmAnyRef",
            644
        );
        union_!(
            WASM_STRING_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            Ptr::to(&mut WASM_ANY_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringRef, kWasmStructRef, module1).type",
            c"kWasmAnyRef.AsNonI31()",
            645
        );
        union_!(
            WASM_STRING_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            Ptr::to(&mut WASM_ANY_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringRef, kWasmArrayRef, module1).type",
            c"kWasmAnyRef.AsNonI31()",
            646
        );
        union_!(
            WASM_STRING_REF.to_value_type(),
            WASM_FUNC_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringRef, kWasmFuncRef, module1).type",
            c"kWasmTop",
            647
        );
        union_!(
            WASM_STRING_VIEW_ITER.to_value_type(),
            WASM_STRING_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringViewIter, kWasmStringRef, module1).type",
            c"kWasmTop",
            648
        );
        union_!(
            WASM_STRING_VIEW_WTF8.to_value_type(),
            WASM_STRING_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringViewWtf8, kWasmStringRef, module1).type",
            c"kWasmTop",
            649
        );
        union_!(
            WASM_STRING_VIEW_WTF16.to_value_type(),
            WASM_STRING_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringViewWtf16, kWasmStringRef, module1).type",
            c"kWasmTop",
            650
        );
        union_!(
            WASM_STRING_VIEW_ITER.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringViewIter, kWasmAnyRef, module1).type",
            c"kWasmTop",
            651
        );
        union_!(
            WASM_STRING_VIEW_WTF8.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringViewWtf8, kWasmAnyRef, module1).type",
            c"kWasmTop",
            652
        );
        union_!(
            WASM_STRING_VIEW_WTF16.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStringViewWtf16, kWasmAnyRef, module1).type",
            c"kWasmTop",
            653
        );
        union_!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmNullFuncRef, kWasmEqRef, module1).type",
            c"kWasmTop",
            654
        );
        union_!(
            WASM_WAITQUEUE_REF.to_value_type(),
            WASM_NULL_WAITQUEUE_REF.to_value_type(),
            WASM_WAITQUEUE_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmWaitqueueRef, kWasmNullWaitqueueRef, module1).type",
            c"kWasmWaitqueueRef",
            655
        );
        union_!(
            WASM_WAITQUEUE_REF.to_value_type(),
            ref_any_shared,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmWaitqueueRef, kRefAnyShared, module1).type",
            c"kWasmTop",
            656
        );
        intersection!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExternRef, kWasmEqRef, module1).type",
            c"kWasmBottom",
            658
        );
        intersection!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExternRef, kWasmStructRef, module1).type",
            c"kWasmBottom",
            659
        );
        intersection!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_I31_REF.as_non_null().to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExternRef, kWasmI31Ref.AsNonNull(), module1).type",
            c"kWasmBottom",
            660
        );
        intersection!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExternRef, kWasmArrayRef, module1).type",
            c"kWasmBottom",
            661
        );
        intersection!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExternRef, kWasmNullRef, module1).type",
            c"kWasmBottom",
            662
        );
        intersection!(
            WASM_EXTERN_REF.to_value_type(),
            WASM_FUNC_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExternRef, kWasmFuncRef, module1).type",
            c"kWasmBottom",
            663
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmEqRef, module1).type",
            c"kWasmBottom",
            664
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmStructRef, module1).type",
            c"kWasmBottom",
            665
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_I31_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmI31Ref, module1).type",
            c"kWasmBottom",
            666
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmArrayRef, module1).type",
            c"kWasmBottom",
            667
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmNullRef, module1).type",
            c"kWasmBottom",
            668
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
            WASM_NULL_EXTERN_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmExternRef, module1).type",
            c"kWasmNullExternRef",
            669
        );
        intersection!(
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_EXTERN_REF.as_non_null().to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullExternRef, kWasmExternRef.AsNonNull(), module1).type",
            c"kWasmBottom",
            670
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmEqRef, module1).type",
            c"kWasmBottom",
            671
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_ANY_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmAnyRef, module1).type",
            c"kWasmBottom",
            672
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_FUNC_REF.as_non_null().to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmFuncRef.AsNonNull(), module1).type",
            c"kWasmBottom",
            673
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmNullRef, module1).type",
            c"kWasmBottom",
            674
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_NULL_EXTERN_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmNullExternRef, module1).type",
            c"kWasmNullExternRef",
            676
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.as_non_null().to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString.AsNonNull(), kWasmNullExternRef, module1).type",
            c"kWasmBottom",
            678
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_EXTERN_REF.to_value_type(),
            WASM_REF_NULL_EXTERN_STRING_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmExternRef, module1).type",
            c"kWasmRefNullExternString",
            680
        );
        intersection!(
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_EXTERN_REF.as_non_null().to_value_type(),
            Ptr::to(&mut WASM_REF_NULL_EXTERN_STRING.as_non_null()),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmRefNullExternString, kWasmExternRef.AsNonNull(), module1).type",
            c"kWasmRefNullExternString.AsNonNull()",
            682
        );
        intersection!(
            WASM_WAITQUEUE_REF.to_value_type(),
            WASM_NULL_WAITQUEUE_REF.to_value_type(),
            WASM_NULL_WAITQUEUE_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmWaitqueueRef, kWasmNullWaitqueueRef, module1).type",
            c"kWasmNullWaitqueueRef",
            683
        );
        intersection!(
            WASM_WAITQUEUE_REF.to_value_type(),
            ref_any_shared,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmWaitqueueRef, kRefAnyShared, module1).type",
            c"kWasmBottom",
            684
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, kWasmEqRef, module1).type",
            c"kWasmBottom",
            686
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, kWasmStructRef, module1).type",
            c"kWasmBottom",
            687
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            WASM_I31_REF.as_non_null().to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, kWasmI31Ref.AsNonNull(), module1).type",
            c"kWasmBottom",
            688
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, kWasmArrayRef, module1).type",
            c"kWasmBottom",
            689
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, kWasmNullRef, module1).type",
            c"kWasmBottom",
            690
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, kWasmNullExternRef, module1).type",
            c"kWasmBottom",
            691
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_EQ_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmEqRef, module1).type",
            c"kWasmBottom",
            692
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmStructRef, module1).type",
            c"kWasmBottom",
            693
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_I31_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmI31Ref, module1).type",
            c"kWasmBottom",
            694
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmArrayRef, module1).type",
            c"kWasmBottom",
            695
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmNullRef, module1).type",
            c"kWasmBottom",
            696
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_FUNC_REF.to_value_type(),
            WASM_NULL_FUNC_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmFuncRef, module1).type",
            c"kWasmNullFuncRef",
            697
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_FUNC_REF.as_non_null().to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmFuncRef.AsNonNull(), module1).type",
            c"kWasmBottom",
            698
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            WASM_NULL_EXTERN_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, kWasmNullExternRef, module1).type",
            c"kWasmBottom",
            699
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_STRUCT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmEqRef, kWasmStructRef, module1).type",
            c"kWasmStructRef",
            701
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            WASM_I31_REF.to_value_type(),
            WASM_I31_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmEqRef, kWasmI31Ref, module1).type",
            c"kWasmI31Ref",
            702
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_ARRAY_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmEqRef, kWasmArrayRef, module1).type",
            c"kWasmArrayRef",
            703
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmEqRef, kWasmNullRef, module1).type",
            c"kWasmNullRef",
            704
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            WASM_FUNC_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmEqRef, kWasmFuncRef, module1).type",
            c"kWasmBottom",
            705
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_I31_REF.to_value_type(),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmStructRef, kWasmI31Ref, module1).type",
            c"kWasmNullRef",
            706
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmStructRef, kWasmArrayRef, module1).type",
            c"kWasmNullRef",
            707
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmStructRef, kWasmNullRef, module1).type",
            c"kWasmNullRef",
            708
        );
        intersection!(
            WASM_I31_REF.to_value_type(),
            WASM_ARRAY_REF.to_value_type(),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmI31Ref, kWasmArrayRef, module1).type",
            c"kWasmNullRef",
            709
        );
        intersection!(
            WASM_I31_REF.as_non_null().to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmI31Ref.AsNonNull(), kWasmNullRef, module1).type",
            c"kWasmBottom",
            710
        );
        intersection!(
            WASM_ARRAY_REF.as_non_null().to_value_type(),
            WASM_NULL_REF.to_value_type(),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmArrayRef.AsNonNull(), kWasmNullRef, module1).type",
            c"kWasmBottom",
            711
        );
        let struct_type = ref_s(0, SharedFlag::new(false));
        let array_type = ref_a(2, SharedFlag::new(false));
        let function_type = ref_f(11, SharedFlag::new(false));
        // Abstract vs indexed types.
        union_!(
            WASM_FUNC_REF.to_value_type(),
            function_type,
            WASM_FUNC_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, function_type, module1).type",
            c"kWasmFuncRef",
            718
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            struct_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, struct_type, module1).type",
            c"kWasmTop",
            719
        );
        union_!(
            WASM_FUNC_REF.to_value_type(),
            array_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmFuncRef, array_type, module1).type",
            c"kWasmTop",
            720
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, struct_type, module1).type",
            c"kWasmBottom",
            721
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmFuncRef, array_type, module1).type",
            c"kWasmBottom",
            722
        );
        intersection!(
            WASM_FUNC_REF.to_value_type(),
            function_type,
            function_type.p(),
            module1,
            ValueType,
            c"Intersection(kWasmFuncRef, function_type, module1).type",
            c"function_type",
            723
        );
        union_!(
            WASM_EXN_REF.to_value_type(),
            struct_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmExnRef, struct_type, module1).type",
            c"kWasmTop",
            725
        );
        union_!(
            WASM_EXN_REF.to_value_type(),
            array_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmExnRef, array_type, module1).type",
            c"kWasmTop",
            726
        );
        union_!(
            WASM_EXN_REF.to_value_type(),
            function_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmExnRef, function_type, module1).type",
            c"kWasmTop",
            727
        );
        intersection!(
            WASM_EXN_REF.to_value_type(),
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExnRef, struct_type, module1).type",
            c"kWasmBottom",
            728
        );
        intersection!(
            WASM_EXN_REF.to_value_type(),
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExnRef, array_type, module1).type",
            c"kWasmBottom",
            729
        );
        intersection!(
            WASM_EXN_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmExnRef, function_type, module1).type",
            c"kWasmBottom",
            730
        );
        union_!(
            WASM_NULL_FUNC_REF.to_value_type(),
            function_type,
            Ptr::to(&mut function_type.as_nullable(Nullability::Nullable)),
            module1,
            ValueType,
            c"Union(kWasmNullFuncRef, function_type, module1).type",
            c"function_type.AsNullable()",
            732
        );
        union_!(
            WASM_NULL_FUNC_REF.to_value_type(),
            struct_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmNullFuncRef, struct_type, module1).type",
            c"kWasmTop",
            733
        );
        union_!(
            WASM_NULL_FUNC_REF.to_value_type(),
            array_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmNullFuncRef, array_type, module1).type",
            c"kWasmTop",
            734
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, struct_type, module1).type",
            c"kWasmBottom",
            735
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            struct_type.as_nullable(Nullability::Nullable),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, struct_type.AsNullable(), module1).type",
            c"kWasmBottom",
            736
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, array_type, module1).type",
            c"kWasmBottom",
            737
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            array_type.as_nullable(Nullability::Nullable),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, array_type.AsNullable(), module1).type",
            c"kWasmBottom",
            738
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, function_type, module1).type",
            c"kWasmBottom",
            739
        );
        intersection!(
            WASM_NULL_FUNC_REF.to_value_type(),
            function_type.as_nullable(Nullability::Nullable),
            WASM_NULL_FUNC_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullFuncRef, function_type.AsNullable(), module1).type",
            c"kWasmNullFuncRef",
            740
        );
        union_!(
            WASM_EQ_REF.to_value_type(),
            struct_type,
            WASM_EQ_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmEqRef, struct_type, module1).type",
            c"kWasmEqRef",
            742
        );
        union_!(
            WASM_EQ_REF.to_value_type(),
            array_type,
            WASM_EQ_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmEqRef, array_type, module1).type",
            c"kWasmEqRef",
            743
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            struct_type,
            struct_type.p(),
            module1,
            ValueType,
            c"Intersection(kWasmEqRef, struct_type, module1).type",
            c"struct_type",
            744
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            array_type,
            array_type.p(),
            module1,
            ValueType,
            c"Intersection(kWasmEqRef, array_type, module1).type",
            c"array_type",
            745
        );
        intersection!(
            WASM_EQ_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmEqRef, function_type, module1).type",
            c"kWasmBottom",
            746
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            struct_type,
            WASM_STRUCT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, struct_type, module1).type",
            c"kWasmStructRef",
            748
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            array_type,
            Ptr::to(&mut WASM_EQ_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, array_type, module1).type",
            c"kWasmEqRef.AsNonI31()",
            749
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            function_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, function_type, module1).type",
            c"kWasmTop",
            750
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            struct_type,
            struct_type.p(),
            module1,
            ValueType,
            c"Intersection(kWasmStructRef, struct_type, module1).type",
            c"struct_type",
            751
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmStructRef, array_type, module1).type",
            c"kWasmBottom",
            752
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmStructRef, function_type, module1).type",
            c"kWasmBottom",
            753
        );
        union_!(
            WASM_I31_REF.to_value_type(),
            struct_type,
            Ptr::to(&mut struct_type.as_nullable(Nullability::Nullable).as_can_be_i31(true)),
            module1,
            ValueType,
            c"Union(kWasmI31Ref, struct_type, module1).type",
            c"struct_type.AsNullable().AsCanBeI31()",
            755
        );
        union_!(
            WASM_I31_REF.to_value_type(),
            array_type,
            Ptr::to(&mut array_type.as_nullable(Nullability::Nullable).as_can_be_i31(true)),
            module1,
            ValueType,
            c"Union(kWasmI31Ref, array_type, module1).type",
            c"array_type.AsNullable().AsCanBeI31()",
            756
        );
        intersection!(
            WASM_I31_REF.to_value_type(),
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmI31Ref, struct_type, module1).type",
            c"kWasmBottom",
            757
        );
        intersection!(
            WASM_I31_REF.to_value_type(),
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmI31Ref, array_type, module1).type",
            c"kWasmBottom",
            758
        );
        intersection!(
            WASM_I31_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmI31Ref, function_type, module1).type",
            c"kWasmBottom",
            759
        );
        union_!(
            WASM_ARRAY_REF.to_value_type(),
            struct_type,
            Ptr::to(&mut WASM_EQ_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(kWasmArrayRef, struct_type, module1).type",
            c"kWasmEqRef.AsNonI31()",
            761
        );
        union_!(
            WASM_ARRAY_REF.to_value_type(),
            array_type,
            WASM_ARRAY_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmArrayRef, array_type, module1).type",
            c"kWasmArrayRef",
            762
        );
        union_!(
            WASM_ARRAY_REF.to_value_type(),
            function_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmArrayRef, function_type, module1).type",
            c"kWasmTop",
            763
        );
        intersection!(
            WASM_ARRAY_REF.to_value_type(),
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmArrayRef, struct_type, module1).type",
            c"kWasmBottom",
            764
        );
        intersection!(
            WASM_ARRAY_REF.to_value_type(),
            array_type,
            array_type.p(),
            module1,
            ValueType,
            c"Intersection(kWasmArrayRef, array_type, module1).type",
            c"array_type",
            765
        );
        intersection!(
            WASM_ARRAY_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmArrayRef, function_type, module1).type",
            c"kWasmBottom",
            766
        );
        union_!(
            WASM_NULL_REF.to_value_type(),
            struct_type,
            Ptr::to(&mut struct_type.as_nullable(Nullability::Nullable)),
            module1,
            ValueType,
            c"Union(kWasmNullRef, struct_type, module1).type",
            c"struct_type.AsNullable()",
            768
        );
        union_!(
            WASM_NULL_REF.to_value_type(),
            array_type,
            Ptr::to(&mut array_type.as_nullable(Nullability::Nullable)),
            module1,
            ValueType,
            c"Union(kWasmNullRef, array_type, module1).type",
            c"array_type.AsNullable()",
            769
        );
        union_!(
            WASM_NULL_REF.to_value_type(),
            function_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmNullRef, function_type, module1).type",
            c"kWasmTop",
            770
        );
        intersection!(
            WASM_NULL_REF.to_value_type(),
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullRef, struct_type, module1).type",
            c"kWasmBottom",
            771
        );
        intersection!(
            WASM_NULL_REF.to_value_type(),
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullRef, array_type, module1).type",
            c"kWasmBottom",
            772
        );
        intersection!(
            WASM_NULL_REF.to_value_type(),
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullRef, function_type, module1).type",
            c"kWasmBottom",
            773
        );
        intersection!(
            WASM_NULL_REF.to_value_type(),
            struct_type.as_nullable(Nullability::Nullable),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullRef, struct_type.AsNullable(), module1).type",
            c"kWasmNullRef",
            774
        );
        intersection!(
            WASM_NULL_REF.to_value_type(),
            array_type.as_nullable(Nullability::Nullable),
            WASM_NULL_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullRef, array_type.AsNullable(), module1).type",
            c"kWasmNullRef",
            775
        );
        intersection!(
            WASM_NULL_REF.to_value_type(),
            function_type.as_nullable(Nullability::Nullable),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmNullRef, function_type.AsNullable(), module1).type",
            c"kWasmBottom",
            776
        );
        union_!(
            struct_type,
            WASM_STRING_REF.to_value_type(),
            Ptr::to(&mut WASM_ANY_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(struct_type, kWasmStringRef, module1).type",
            c"kWasmAnyRef.AsNonI31()",
            778
        );
        union_!(
            array_type,
            WASM_STRING_REF.to_value_type(),
            Ptr::to(&mut WASM_ANY_REF.as_non_i31()),
            module1,
            IndependentHeapType,
            c"Union(array_type, kWasmStringRef, module1).type",
            c"kWasmAnyRef.AsNonI31()",
            779
        );
        union_!(
            function_type,
            WASM_STRING_REF.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(function_type, kWasmStringRef, module1).type",
            c"kWasmTop",
            780
        );
        union_!(
            struct_type,
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(struct_type, kWasmRefNullExternString, module1).type",
            c"kWasmTop",
            782
        );
        union_!(
            array_type,
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(array_type, kWasmRefNullExternString, module1).type",
            c"kWasmTop",
            783
        );
        union_!(
            function_type,
            WASM_REF_NULL_EXTERN_STRING.to_value_type(),
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(function_type, kWasmRefNullExternString, module1).type",
            c"kWasmTop",
            784
        );
        // Indexed types of different kinds.
        union_!(
            struct_type,
            array_type,
            Ptr::to(&mut ref_eq.as_non_i31()),
            module1,
            ValueType,
            c"Union(struct_type, array_type, module1).type",
            c"kRefEq.AsNonI31()",
            787
        );
        intersection!(
            struct_type,
            array_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(struct_type, array_type, module1).type",
            c"kWasmBottom",
            788
        );
        intersection!(
            struct_type,
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(struct_type, function_type, module1).type",
            c"kWasmBottom",
            789
        );
        intersection!(
            array_type,
            function_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(array_type, function_type, module1).type",
            c"kWasmBottom",
            790
        );
        // Nullable vs. non-nullable.
        union_!(
            struct_type,
            struct_type.as_nullable(Nullability::Nullable),
            Ptr::to(&mut struct_type.as_nullable(Nullability::Nullable)),
            module1,
            ValueType,
            c"Union(struct_type, struct_type.AsNullable(), module1).type",
            c"struct_type.AsNullable()",
            793
        );
        intersection!(
            struct_type,
            struct_type.as_nullable(Nullability::Nullable),
            struct_type.p(),
            module1,
            ValueType,
            c"Intersection(struct_type, struct_type.AsNullable(), module1).type",
            c"struct_type",
            794
        );
        union_!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_STRUCT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(kWasmStructRef, kWasmStructRef, module1).type",
            c"kWasmStructRef",
            795
        );
        intersection!(
            WASM_STRUCT_REF.to_value_type(),
            WASM_STRUCT_REF.to_value_type(),
            WASM_STRUCT_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(kWasmStructRef, kWasmStructRef, module1).type",
            c"kWasmStructRef",
            796
        );
        // Concrete types of the same kind.
        // Subtyping relation.
        union_!(
            ref_null_s(4, SharedFlag::new(false)),
            ref_s(1, SharedFlag::new(false)),
            Ptr::to(&mut ref_null_s(1, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Union(refNullS(4), refS(1), module1).type",
            c"refNullS(1)",
            800
        );
        intersection!(
            ref_null_s(4, SharedFlag::new(false)),
            ref_s(1, SharedFlag::new(false)),
            Ptr::to(&mut ref_s(4, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Intersection(refNullS(4), refS(1), module1).type",
            c"refS(4)",
            801
        );
        intersection!(
            ref_null_s(1, SharedFlag::new(false)),
            ref_null_s(4, SharedFlag::new(false)),
            Ptr::to(&mut ref_null_s(4, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Intersection(refNullS(1), refNullS(4), module1).type",
            c"refNullS(4)",
            802
        );
        intersection!(
            ref_s(0, SharedFlag::new(false)),
            ref_s(1, SharedFlag::new(false)),
            Ptr::to(&mut ref_s(1, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Intersection(refS(0), refS(1), module1).type",
            c"refS(1)",
            803
        );
        intersection!(
            ref_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact),
            ref_s(1, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refS(0).AsExact(), refS(1), module1).type",
            c"kWasmBottom",
            804
        );
        intersection!(
            ref_s(0, SharedFlag::new(false)),
            ref_s(1, SharedFlag::new(false)).as_exact(Exactness::Exact),
            Ptr::to(&mut ref_s(1, SharedFlag::new(false)).as_exact(Exactness::Exact)),
            module1,
            ValueType,
            c"Intersection(refS(0), refS(1).AsExact(), module1).type",
            c"refS(1).AsExact()",
            805
        );
        intersection!(
            ref_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact),
            ref_s(1, SharedFlag::new(false)).as_exact(Exactness::Exact),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refS(0).AsExact(), refS(1).AsExact(), module1).type",
            c"kWasmBottom",
            806
        );
        // Common ancestor.
        union_!(
            ref_s(4, SharedFlag::new(false)),
            ref_s(31, SharedFlag::new(false)),
            Ptr::to(&mut ref_s(1, SharedFlag::new(false))),
            module1,
            ValueType,
            c"Union(refS(4), refS(31), module1).type",
            c"refS(1)",
            808
        );
        intersection!(
            ref_s(4, SharedFlag::new(false)),
            ref_s(31, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refS(4), refS(31), module1).type",
            c"kWasmBottom",
            809
        );
        // No common ancestor.
        union_!(
            ref_a(6, SharedFlag::new(false)),
            ref_null_a(2, SharedFlag::new(false)),
            WASM_ARRAY_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(refA(6), refNullA(2), module1).type",
            c"kWasmArrayRef",
            811
        );
        intersection!(
            ref_a(6, SharedFlag::new(false)),
            ref_null_a(2, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refA(6), refNullA(2), module1).type",
            c"kWasmBottom",
            812
        );
        union_!(
            ref_s(0, SharedFlag::new(false)),
            ref_s(17, SharedFlag::new(false)),
            Ptr::to(&mut WASM_STRUCT_REF.as_non_null()),
            module1,
            IndependentHeapType,
            c"Union(refS(0), refS(17), module1).type",
            c"kWasmStructRef.AsNonNull()",
            813
        );
        intersection!(
            ref_s(0, SharedFlag::new(false)),
            ref_s(17, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refS(0), refS(17), module1).type",
            c"kWasmBottom",
            814
        );
        union_!(
            ref_f(10, SharedFlag::new(false)),
            ref_null_f(11, SharedFlag::new(false)),
            WASM_FUNC_REF_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(refF(10), refNullF(11), module1).type",
            c"kWasmFuncRef",
            815
        );
        intersection!(
            ref_f(10, SharedFlag::new(false)),
            ref_null_f(11, SharedFlag::new(false)),
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(refF(10), refNullF(11), module1).type",
            c"kWasmBottom",
            816
        );
        // Shared types
        let struct_shared = ref_s(40, SharedFlag::new(true));
        let function_shared = ref_f(41, SharedFlag::new(true));
        union_!(
            struct_shared,
            struct_shared.as_nullable(Nullability::Nullable),
            Ptr::to(&mut struct_shared.as_nullable(Nullability::Nullable)),
            module1,
            ValueType,
            c"Union(struct_shared, struct_shared.AsNullable(), module1).type",
            c"struct_shared.AsNullable()",
            821
        );
        union_!(
            struct_shared,
            struct_type,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(struct_shared, struct_type, module1).type",
            c"kWasmTop",
            822
        );
        union_!(
            struct_shared,
            function_shared,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(struct_shared, function_shared, module1).type",
            c"kWasmTop",
            823
        );
        union_!(
            struct_shared,
            ref_i31_shared,
            Ptr::to(&mut struct_shared.as_can_be_i31(true)),
            module1,
            ValueType,
            c"Union(struct_shared, kRefI31Shared, module1).type",
            c"struct_shared.AsCanBeI31()",
            824
        );
        union_!(
            struct_shared,
            ref_any_shared,
            ref_any_shared.p(),
            module1,
            ValueType,
            c"Union(struct_shared, kRefAnyShared, module1).type",
            c"kRefAnyShared",
            825
        );
        union_!(
            struct_shared,
            ref_none_shared,
            struct_shared.p(),
            module1,
            ValueType,
            c"Union(struct_shared, kRefNoneShared, module1).type",
            c"struct_shared",
            826
        );
        union_!(
            struct_shared,
            ref_any,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(struct_shared, kRefAny, module1).type",
            c"kWasmTop",
            827
        );
        intersection!(
            struct_shared,
            struct_shared.as_nullable(Nullability::Nullable),
            struct_shared.p(),
            module1,
            ValueType,
            c"Intersection(struct_shared, struct_shared.AsNullable(), module1).type",
            c"struct_shared",
            828
        );
        intersection!(
            struct_shared,
            struct_type,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(struct_shared, struct_type, module1).type",
            c"kWasmBottom",
            829
        );
        intersection!(
            struct_shared,
            function_shared,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(struct_shared, function_shared, module1).type",
            c"kWasmBottom",
            830
        );
        intersection!(
            struct_shared.as_nullable(Nullability::Nullable),
            ref_null_i31_shared,
            ref_null_none_shared.p(),
            module1,
            ValueType,
            c"Intersection(struct_shared.AsNullable(), kRefNullI31Shared, module1).type",
            c"kRefNullNoneShared",
            832
        );
        intersection!(
            struct_shared,
            ref_any_shared,
            struct_shared.p(),
            module1,
            ValueType,
            c"Intersection(struct_shared, kRefAnyShared, module1).type",
            c"struct_shared",
            833
        );
        intersection!(
            struct_shared.as_nullable(Nullability::Nullable),
            ref_null_none_shared,
            ref_null_none_shared.p(),
            module1,
            ValueType,
            c"Intersection(struct_shared.AsNullable(), kRefNullNoneShared, module1).type",
            c"kRefNullNoneShared",
            835
        );
        intersection!(
            struct_shared,
            ref_any,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(struct_shared, kRefAny, module1).type",
            c"kWasmBottom",
            836
        );
        union_!(
            function_shared,
            ref_func_shared,
            ref_func_shared.p(),
            module1,
            ValueType,
            c"Union(function_shared, kRefFuncShared, module1).type",
            c"kRefFuncShared",
            837
        );
        union_!(
            function_shared,
            ref_func,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(function_shared, kRefFunc, module1).type",
            c"kWasmTop",
            838
        );
        union_!(
            function_shared,
            ref_eq_shared,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(function_shared, kRefEqShared, module1).type",
            c"kWasmTop",
            839
        );
        union_!(
            function_shared,
            ref_no_func_shared,
            function_shared.p(),
            module1,
            ValueType,
            c"Union(function_shared, kRefNoFuncShared, module1).type",
            c"function_shared",
            840
        );
        union_!(
            function_shared,
            ref_no_extern_shared,
            WASM_TOP_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Union(function_shared, kRefNoExternShared, module1).type",
            c"kWasmTop",
            841
        );
        intersection!(
            function_shared,
            ref_func_shared,
            function_shared.p(),
            module1,
            ValueType,
            c"Intersection(function_shared, kRefFuncShared, module1).type",
            c"function_shared",
            842
        );
        intersection!(
            function_shared,
            ref_func,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(function_shared, kRefFunc, module1).type",
            c"kWasmBottom",
            843
        );
        intersection!(
            function_shared,
            ref_eq_shared,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(function_shared, kRefEqShared, module1).type",
            c"kWasmBottom",
            844
        );
        intersection!(
            function_shared.as_nullable(Nullability::Nullable),
            ref_null_no_func_shared,
            ref_null_no_func_shared.p(),
            module1,
            ValueType,
            c"Intersection(function_shared.AsNullable(), kRefNullNoFuncShared, module1).type",
            c"kRefNullNoFuncShared",
            846
        );
        intersection!(
            function_shared,
            ref_no_extern_shared,
            WASM_BOTTOM_STATIC.p(),
            module1,
            IndependentHeapType,
            c"Intersection(function_shared, kRefNoExternShared, module1).type",
            c"kWasmBottom",
            847
        );
        // Orthogonal can_be_i31 tests.
        {
            expect_true!(
                WASM_I31_REF.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmI31Ref.can_be_i31()",
                851
            );
            expect_true!(
                WASM_I31_REF.is_nullable(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmI31Ref.is_nullable()",
                852
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_generic_kind(c"kWasmI31Ref.generic_kind()".p(), c"GenericKind::kI31".p(), Ptr::to(&mut WASM_I31_REF.generic_kind()), Ptr::to(&mut generic_kind::I31)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            853,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    WASM_I31_REF_STATIC.p().name(t.p());
                    EqHelper::compare::<string, [i8; 7], ()>(
                        gtest_ar.p(),
                        c"kWasmI31Ref.name()".p(),
                        c"\"i31ref\"".p(),
                        t.live(),
                        Ptr::new(rt::literal(b"i31ref\0")),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            854,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false!(
                WASM_I31_REF.is_uninhabited(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmI31Ref.is_uninhabited()",
                855
            );
            expect_true!(
                WASM_REF_I31.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmRefI31.can_be_i31()",
                857
            );
            expect_false!(
                WASM_REF_I31.is_nullable(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmRefI31.is_nullable()",
                858
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_generic_kind(c"kWasmRefI31.generic_kind()".p(), c"GenericKind::kI31".p(), Ptr::to(&mut WASM_REF_I31.generic_kind()), Ptr::to(&mut generic_kind::I31)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            859,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    WASM_REF_I31_STATIC.p().name(t.p());
                    EqHelper::compare::<string, [i8; 10], ()>(
                        gtest_ar.p(),
                        c"kWasmRefI31.name()".p(),
                        c"\"(ref i31)\"".p(),
                        t.live(),
                        Ptr::new(rt::literal(b"(ref i31)\0")),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            860,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false!(
                WASM_REF_I31.is_uninhabited(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmRefI31.is_uninhabited()",
                861
            );
            expect_true!(
                WASM_EQ_REF.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmEqRef.can_be_i31()",
                863
            );
            expect_true!(
                WASM_EQ_REF.is_nullable(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmEqRef.is_nullable()",
                864
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_generic_kind(c"kWasmEqRef.generic_kind()".p(), c"GenericKind::kEq".p(), Ptr::to(&mut WASM_EQ_REF.generic_kind()), Ptr::to(&mut generic_kind::EQ)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            865,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    WASM_EQ_REF_STATIC.p().name(t.p());
                    EqHelper::compare::<string, [i8; 6], ()>(
                        gtest_ar.p(),
                        c"kWasmEqRef.name()".p(),
                        c"\"eqref\"".p(),
                        t.live(),
                        Ptr::new(rt::literal(b"eqref\0")),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            866,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_true!(
                WASM_ANY_REF.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmAnyRef.can_be_i31()",
                868
            );
            expect_true!(
                WASM_ANY_REF.is_nullable(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmAnyRef.is_nullable()",
                869
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_generic_kind(c"kWasmAnyRef.generic_kind()".p(), c"GenericKind::kAny".p(), Ptr::to(&mut WASM_ANY_REF.generic_kind()), Ptr::to(&mut generic_kind::ANY)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            870,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    WASM_ANY_REF_STATIC.p().name(t.p());
                    EqHelper::compare::<string, [i8; 7], ()>(
                        gtest_ar.p(),
                        c"kWasmAnyRef.name()".p(),
                        c"\"anyref\"".p(),
                        t.live(),
                        Ptr::new(rt::literal(b"anyref\0")),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            871,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_false!(
                WASM_NULL_REF.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmNullRef.can_be_i31()",
                873
            );
            expect_true!(
                WASM_NULL_REF.is_nullable(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmNullRef.is_nullable()",
                874
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_generic_kind(c"kWasmNullRef.generic_kind()".p(), c"GenericKind::kNone".p(), Ptr::to(&mut WASM_NULL_REF.generic_kind()), Ptr::to(&mut generic_kind::NONE)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            875,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    WASM_NULL_REF_STATIC.p().name(t.p());
                    EqHelper::compare::<string, [i8; 8], ()>(
                        gtest_ar.p(),
                        c"kWasmNullRef.name()".p(),
                        c"\"nullref\"".p(),
                        t.live(),
                        Ptr::new(rt::literal(b"nullref\0")),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            876,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                Ptr::to(&mut ValueType { base: WASM_I31_REF.as_non_i31().base.base }),
                WASM_NULL_REF_STATIC.p(),
                ValueType,
                IndependentHeapType,
                c"ValueType{kWasmI31Ref.AsNonI31()}",
                c"kWasmNullRef",
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                877
            );
            expect_eq!(
                Ptr::to(&mut ValueType { base: WASM_NULL_REF.as_can_be_i31(true).base.base }),
                WASM_I31_REF_STATIC.p(),
                ValueType,
                IndependentHeapType,
                c"ValueType{kWasmNullRef.AsCanBeI31()}",
                c"kWasmI31Ref",
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                878
            );
            expect_false!(
                WASM_REF_NONE.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmRefNone.can_be_i31()",
                880
            );
            expect_false!(
                WASM_REF_NONE.is_nullable(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmRefNone.is_nullable()",
                881
            );
            expect_true!(
                WASM_REF_NONE.is_uninhabited(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"kWasmRefNone.is_uninhabited()",
                882
            );
            expect_eq!(
                Ptr::to(&mut ValueType { base: WASM_REF_I31.as_non_i31().base.base }),
                WASM_REF_NONE_STATIC.p(),
                ValueType,
                IndependentHeapType,
                c"ValueType{kWasmRefI31.AsNonI31()}",
                c"kWasmRefNone",
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                883
            );
            expect_eq!(
                Ptr::to(&mut ValueType { base: WASM_REF_NONE.as_can_be_i31(true).base.base }),
                WASM_REF_I31_STATIC.p(),
                ValueType,
                IndependentHeapType,
                c"ValueType{kWasmRefNone.AsCanBeI31()}",
                c"kWasmRefI31",
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                884
            );
            // Finer-grained union/intersection cases with can_be_i31:
            let struct_or_i31 = ref_s(0, SharedFlag::new(false)).as_can_be_i31(true);
            let array_or_i31 = ref_a(2, SharedFlag::new(false)).as_can_be_i31(true);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    struct_or_i31.name(t.p());
                    EqHelper::compare::<string, [i8; 12], ()>(
                        gtest_ar.p(),
                        c"struct_or_i31.name()".p(),
                        c"\"(ref 0)|i31\"".p(),
                        t.live(),
                        Ptr::new(rt::literal(b"(ref 0)|i31\0")),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            889,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            union_!(
                ref_s(0, SharedFlag::new(false)),
                WASM_REF_I31.to_value_type(),
                struct_or_i31.p(),
                module1,
                ValueType,
                c"Union(refS(0), kWasmRefI31, module1).type",
                c"struct_or_i31",
                890
            );
            union_!(
                ref_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact),
                WASM_REF_I31.to_value_type(),
                Ptr::to(&mut ref_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact).as_can_be_i31(true)),
                module1,
                ValueType,
                c"Union(refS(0).AsExact(), kWasmRefI31, module1).type",
                c"refS(0).AsExact().AsCanBeI31()",
                891
            );
            // Union of struct and array is eq WITHOUT i31:
            let eq_no_i31 = WASM_EQ_REF.as_non_null().as_non_i31().to_value_type();
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, string);
                    eq_no_i31.name(t.p());
                    EqHelper::compare::<string, [i8; 15], ()>(
                        gtest_ar.p(),
                        c"eq_no_i31.name()".p(),
                        c"\"(ref eq)∖i31\"".p(),
                        t.live(),
                        c"(ref eq)∖i31".p().cast(),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            895,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            union_!(
                ref_s(0, SharedFlag::new(false)),
                ref_a(2, SharedFlag::new(false)),
                eq_no_i31.p(),
                module1,
                ValueType,
                c"Union(refS(0), refA(2), module1).type",
                c"eq_no_i31",
                896
            );
            expect_false!(
                eq_no_i31.can_be_i31(),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"eq_no_i31.can_be_i31()",
                897
            );
            expect_true!(
                heap_types_unrelated(eq_no_i31.heap_type(), WASM_REF_I31.heap_type(), module1),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"HeapTypesUnrelated(eq_no_i31.heap_type(), kWasmRefI31.heap_type(), module1)",
                899
            );
            intersection!(
                eq_no_i31,
                WASM_REF_I31.to_value_type(),
                WASM_BOTTOM_STATIC.p(),
                module1,
                IndependentHeapType,
                c"Intersection(eq_no_i31, kWasmRefI31, module1).type",
                c"kWasmBottom",
                900
            );
            union_!(
                eq_no_i31,
                WASM_REF_I31.to_value_type(),
                Ptr::to(&mut WASM_EQ_REF.as_non_null()),
                module1,
                IndependentHeapType,
                c"Union(eq_no_i31, kWasmRefI31, module1).type",
                c"kWasmEqRef.AsNonNull()",
                901
            );
            // Intersection of ($s0 | i31) and ($a2 | i31) is i31:
            intersection!(
                struct_or_i31,
                array_or_i31,
                WASM_REF_I31_STATIC.p(),
                module1,
                IndependentHeapType,
                c"Intersection(struct_or_i31, array_or_i31, module1).type",
                c"kWasmRefI31",
                904
            );
            expect_false!(
                heap_types_unrelated(struct_or_i31.heap_type(), array_or_i31.heap_type(), module1),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"HeapTypesUnrelated(struct_or_i31.heap_type(), array_or_i31.heap_type(), module1)",
                906
            );
            expect_true!(heap_types_unrelated(struct_or_i31.as_non_i31().heap_type(), array_or_i31.as_non_i31().heap_type(), module1), c"../../test/unittests/wasm/subtyping-unittest.cc", c"HeapTypesUnrelated(struct_or_i31.AsNonI31().heap_type(), array_or_i31.AsNonI31().heap_type(), module1)", 909);
            // Subtyping and intersection with struct hierarchy ($1 <: $0):
            let s0 = ref_s(0, SharedFlag::new(false));
            let s1 = ref_s(1, SharedFlag::new(false));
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s0, s0_i31, module1)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            916,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s0, s0_i31, module1, module2)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            916,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_subtype_of_value_type(
                            WASM_REF_I31.to_value_type(),
                            s0_i31,
                            module1
                        )),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(kWasmRefI31, s0_i31, module1)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            917,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(is_subtype_of_value_type_with_super_module(
                            WASM_REF_I31.to_value_type(),
                            s0_i31,
                            module1,
                            module2
                        )),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(kWasmRefI31, s0_i31, module1, module2)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            917,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s1_i31, s0_i31, module1)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            918,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s1_i31, s0_i31, module1, module2)".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            918,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s1_i31, s0, module1)".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            919,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s1_i31, s0, module1, module2)".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            919,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s0, s1_i31, module1)".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            920,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"IsSubtypeOf(s0, s1_i31, module1, module2)".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            920,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            expect_false!(
                heap_types_unrelated(s1_i31.heap_type(), s0.heap_type(), module1),
                c"../../test/unittests/wasm/subtyping-unittest.cc",
                c"HeapTypesUnrelated(s1_i31.heap_type(), s0.heap_type(), module1)",
                922
            );
            intersection!(
                s1_i31,
                s0,
                s1.p(),
                module1,
                ValueType,
                c"Intersection(s1_i31, s0, module1).type",
                c"s1",
                923
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<ValueType, ValueType, ()>(c"Union(s1_i31, s0, module1).type".p(), c"s0_i31".p(), Ptr::to(&mut wasm_subtyping::union_(s1_i31, s0, module1).type_), s0_i31.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                        924,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Generic test covering all kinds of always applicable rules (like
        // commutativity).
        rt::scoped!(vector<ValueType, allocator<ValueType>>, test_types = vector::<ValueType, allocator<ValueType>>::new());
        test_types.reserve(rt::len(NUMERIC_TYPES.p()) + rt::len(REF_TYPES.p()) + 20);
        test_types.insert_copy_with_last_ptr(
            __wrap_iter::from_ptr(test_types.end_mut()),
            begin::<ValueType, 7>(NUMERIC_TYPES.p()),
            end::<ValueType, 7>(NUMERIC_TYPES.p()),
        );
        test_types.insert_copy_with_last_ptr(
            __wrap_iter::from_ptr(test_types.end_mut()),
            begin::<ValueType, 35>(REF_TYPES.p()),
            end::<ValueType, 35>(REF_TYPES.p()),
        );
        test_types.push_back_move(WASM_BOTTOM.to_value_type());
        test_types.push_back_move(WASM_TOP.to_value_type());
        {
            rt::local!(t, [ValueType; 14]);
            *t.cast::<ValueType>().m() = ref_null_s(0, SharedFlag::new(false));
            *t.cast::<ValueType>().add(1).m() = ref_s(0, SharedFlag::new(false));
            *t.cast::<ValueType>().add(2).m() = ref_null_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact);
            *t.cast::<ValueType>().add(3).m() = ref_s(0, SharedFlag::new(false)).as_exact(Exactness::Exact);
            *t.cast::<ValueType>().add(4).m() = ref_null_a(2, SharedFlag::new(false));
            *t.cast::<ValueType>().add(5).m() = ref_a(2, SharedFlag::new(false));
            *t.cast::<ValueType>().add(6).m() = ref_null_a(2, SharedFlag::new(false)).as_exact(Exactness::Exact);
            *t.cast::<ValueType>().add(7).m() = ref_a(2, SharedFlag::new(false)).as_exact(Exactness::Exact);
            *t.cast::<ValueType>().add(8).m() = WASM_STRUCT_REF.to_value_type();
            *t.cast::<ValueType>().add(9).m() = WASM_STRUCT_REF.as_non_null().to_value_type();
            *t.cast::<ValueType>().add(10).m() = WASM_ARRAY_REF.to_value_type();
            *t.cast::<ValueType>().add(11).m() = WASM_ARRAY_REF.as_non_null().to_value_type();
            *t.cast::<ValueType>().add(12).m() = WASM_STRING_REF.to_value_type();
            *t.cast::<ValueType>().add(13).m() = WASM_REF_STRING.to_value_type();
            let range = initializer_list::<ValueType>::of(t.raw());
            for base in rt::values(range.begin(), range.end()) {
                test_types.push_back_move(base.as_can_be_i31(true));
            }
        }
        {
            let mut t = rt::room!([ValueType; 4]);
            *t.p().cast::<ValueType>().m() = WASM_EQ_REF.to_value_type();
            *t.p().cast::<ValueType>().add(1).m() = WASM_EQ_REF.as_non_null().to_value_type();
            *t.p().cast::<ValueType>().add(2).m() = WASM_ANY_REF.to_value_type();
            *t.p().cast::<ValueType>().add(3).m() = WASM_ANY_REF.as_non_null().to_value_type();
            let range = initializer_list::<ValueType>::of(t.p().raw());
            for base in rt::values(range.begin(), range.end()) {
                test_types.push_back_move(base.as_non_i31());
            }
        }
        for type_a in rt::values(test_types.begin_mut().__i, test_types.end_mut().__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::object!(string, t = type_a.name());
                rt::object!(string, t_2 = add_str(c"a = ".p(), t));
                gtest_trace.construct_string(c"../../test/unittests/wasm/subtyping-unittest.cc".p(), 951, t_2);
            }
            let _gtest_trace = rt::guard(gtest_trace);
            // Neutral elements: kWasmTop wrt. intersection, kWasmBottom wrt. union.
            intersection!(
                type_a,
                WASM_TOP.to_value_type(),
                type_a.p(),
                module1,
                ValueType,
                c"Intersection(type_a, kWasmTop, module1).type",
                c"type_a",
                953
            );
            union_!(
                type_a,
                WASM_BOTTOM.to_value_type(),
                type_a.p(),
                module1,
                ValueType,
                c"Union(type_a, kWasmBottom, module1).type",
                c"type_a",
                954
            );
            // Absorbing element: kWasmTop wrt. union, kWasmBottom wrt. intersection.
            union_!(
                type_a,
                WASM_TOP.to_value_type(),
                WASM_TOP_STATIC.p(),
                module1,
                IndependentHeapType,
                c"Union(type_a, kWasmTop, module1).type",
                c"kWasmTop",
                956
            );
            intersection!(
                type_a,
                WASM_BOTTOM.to_value_type(),
                WASM_BOTTOM_STATIC.p(),
                module1,
                IndependentHeapType,
                c"Intersection(type_a, kWasmBottom, module1).type",
                c"kWasmBottom",
                957
            );
            union_!(
                type_a,
                type_a,
                type_a.p(),
                module1,
                ValueType,
                c"Union(type_a, type_a, module1).type",
                c"type_a",
                959
            );
            intersection!(
                type_a,
                type_a,
                type_a.p(),
                module1,
                ValueType,
                c"Intersection(type_a, type_a, module1).type",
                c"type_a",
                960
            );
            for type_b in rt::values(test_types.begin_mut().__i, test_types.end_mut().__i) {
                rt::local!(gtest_trace_2, ScopedTrace);
                {
                    rt::object!(string, t = type_b.name());
                    rt::object!(string, t_2 = add_str(c"b = ".p(), t));
                    gtest_trace_2.construct_string(c"../../test/unittests/wasm/subtyping-unittest.cc".p(), 963, t_2);
                }
                let _gtest_trace_2 = rt::guard(gtest_trace_2);
                // There may not be any "cycles" in the type hierarchy.
                if is_subtype_of_value_type(type_a, type_b, module1) && !type_a.eq(type_b) {
                    expect_false!(
                        gtest_are_,
                        is_subtype_of_value_type(type_b, type_a, module1),
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        c"IsSubtypeOf(type_b, type_a, module1)",
                        967
                    );
                }
                // The union of two types is always a super type of both types.
                let union_ab = wasm_subtyping::union_(type_a, type_b, module1).type_;
                expect_true!(
                    is_subtype_of_value_type(type_a, union_ab, module1),
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    c"IsSubtypeOf(type_a, union_ab, module1)",
                    972
                );
                expect_true!(
                    is_subtype_of_value_type(type_b, union_ab, module1),
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    c"IsSubtypeOf(type_b, union_ab, module1)",
                    973
                );
                // The intersection of two types is always a subtype of both types.
                let intersection_ab = wasm_subtyping::intersection(type_a, type_b, module1).type_;
                expect_true!(
                    is_subtype_of_value_type(intersection_ab, type_a, module1),
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    c"IsSubtypeOf(intersection_ab, type_a, module1)",
                    977
                );
                expect_true!(
                    is_subtype_of_value_type(intersection_ab, type_b, module1),
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    c"IsSubtypeOf(intersection_ab, type_b, module1)",
                    978
                );
                if type_a.is_ref() && type_b.is_ref() {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<bool, bool, ()>(c"HeapTypesUnrelated(type_a.heap_type(), type_b.heap_type(), module1)".p(), c"Intersection(type_a.AsNonNull(), type_b.AsNonNull(), module1) .type.is_uninhabited()".p(), Ptr::to(&mut heap_types_unrelated(type_a.heap_type(), type_b.heap_type(), module1)), Ptr::to(&mut wasm_subtyping::intersection(type_a.as_non_null(), type_b.as_non_null(), module1).type_.is_uninhabited())));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                                984,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                // Test commutativity.
                expect_eq!(
                    union_ab.p(),
                    Ptr::to(&mut wasm_subtyping::union_(type_b, type_a, module1).type_),
                    ValueType,
                    ValueType,
                    c"union_ab",
                    c"Union(type_b, type_a, module1).type",
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    988
                );
                expect_eq!(
                    intersection_ab.p(),
                    Ptr::to(&mut wasm_subtyping::intersection(type_b, type_a, module1).type_),
                    ValueType,
                    ValueType,
                    c"intersection_ab",
                    c"Intersection(type_b, type_a, module1).type",
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    989
                );
                // If the union of a and b is b, then a is a subtype of b, so the
                // intersection has to be a.
                expect_eq!(
                    Ptr::to(&mut union_ab.eq(type_b)),
                    Ptr::to(&mut intersection_ab.eq(type_a)),
                    bool,
                    bool,
                    c"union_ab == type_b",
                    c"intersection_ab == type_a",
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    993
                );
                expect_eq!(
                    Ptr::to(&mut union_ab.eq(type_b)),
                    Ptr::to(&mut is_subtype_of_value_type(type_a, type_b, module1)),
                    bool,
                    bool,
                    c"union_ab == type_b",
                    c"IsSubtypeOf(type_a, type_b, module1)",
                    c"../../test/unittests/wasm/subtyping-unittest.cc",
                    994
                );
                for type_c in rt::values(test_types.begin_mut().__i, test_types.end_mut().__i) {
                    rt::local!(gtest_trace_3, ScopedTrace);
                    {
                        rt::object!(string, t = type_c.name());
                        rt::object!(string, t_2 = add_str(c"c = ".p(), t));
                        gtest_trace_3.construct_string(
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            997,
                            t_2,
                        );
                    }
                    let _gtest_trace_3 = rt::guard(gtest_trace_3);
                    // Test associativity.
                    expect_eq!(
                        Ptr::to(
                            &mut wasm_subtyping::union_(
                                type_a,
                                wasm_subtyping::union_(type_b, type_c, module1).type_,
                                module1
                            )
                            .type_
                        ),
                        Ptr::to(&mut wasm_subtyping::union_(union_ab, type_c, module1).type_),
                        ValueType,
                        ValueType,
                        c"Union(type_a, Union(type_b, type_c, module1).type, module1).type",
                        c"Union(union_ab, type_c, module1).type",
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        1001
                    );
                    expect_eq!(
                        Ptr::to(
                            &mut wasm_subtyping::intersection(
                                type_a,
                                wasm_subtyping::intersection(type_b, type_c, module1).type_,
                                module1
                            )
                            .type_
                        ),
                        Ptr::to(&mut wasm_subtyping::intersection(intersection_ab, type_c, module1).type_),
                        ValueType,
                        ValueType,
                        c"Intersection(type_a, Intersection(type_b, type_c, module1).type, module1) .type",
                        c"Intersection(intersection_ab, type_c, module1).type",
                        c"../../test/unittests/wasm/subtyping-unittest.cc",
                        1006
                    );
                    // Test transitivity.
                    if is_subtype_of_value_type(type_a, type_b, module1)
                        && is_subtype_of_value_type(type_b, type_c, module1)
                    {
                        expect_true!(
                            gtest_are_,
                            is_subtype_of_value_type(type_a, type_c, module1),
                            c"../../test/unittests/wasm/subtyping-unittest.cc",
                            c"IsSubtypeOf(type_a, type_c, module1)",
                            1011
                        );
                    }
                    // The Union(a, b) is the most specific supertype of a and b.
                    // Therefore there may not be any type c that is a supertype of a and b
                    // but not a supertype of their union.
                    if is_subtype_of_value_type(type_a, type_c, module1)
                        && is_subtype_of_value_type(type_b, type_c, module1)
                    {
                        expect_true!(
                            gtest_are_,
                            is_subtype_of_value_type(union_ab, type_c, module1),
                            c"../../test/unittests/wasm/subtyping-unittest.cc",
                            c"IsSubtypeOf(union_ab, type_c, module1)",
                            1019
                        );
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmSubtypingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Subtyping".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    107,
                ))
                .0,
            ),
            get_type_id_wasm_subtyping_test(),
            SuiteApiResolver::<WasmSubtypingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                107,
            ),
            SuiteApiResolver::<WasmSubtypingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/subtyping-unittest.cc".p(),
                107,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmSubtypingTestSubtypingTest>(
                    TestFactoryImpl::<WasmSubtypingTestSubtypingTest>::new_wasm_subtyping_test_subtyping_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn construct(&self) {
        WasmSubtypingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_SUBTYPING_TEST_SUBTYPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSubtypingTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: WasmSubtypingTestSubtypingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

macro_rules! not_valid_subtype {
    ($type1:expr, $type2:expr, $module1:expr, $text:literal, $n:literal) => {
        {
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool(crate::src::wasm::wasm_subtyping::valid_subtype_definition($type1.ref_index(), $type2.ref_index(), $module1)), expected_result: false });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/wasm/subtyping-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), $text.p(), c"true".p(), c"false".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
pub(crate) use not_valid_subtype;

macro_rules! union_ {
    ($type1:expr, $type2:expr, $type_result:expr, $module1:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<crate::src::wasm::value_type::ValueType, $t, ()>($text.p(), $text_2.p(), Ptr::to(&mut crate::src::wasm::wasm_subtyping::union_($type1, $type2, $module1).type_), $type_result));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/subtyping-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use union_;

macro_rules! intersection {
    ($type1:expr, $type2:expr, $type_result:expr, $module1:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<crate::src::wasm::value_type::ValueType, $t, ()>($text.p(), $text_2.p(), Ptr::to(&mut crate::src::wasm::wasm_subtyping::intersection($type1, $type2, $module1).type_), $type_result));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/subtyping-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use intersection;

macro_rules! intersection_2 {
    ($gtest_ar:ident, $type1:expr, $type2:expr, $type_result:expr, $module1:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut $gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare::<crate::src::wasm::value_type::ValueType, $t, ()>($text.p(), $text_2.p(), Ptr::to(&mut crate::src::wasm::wasm_subtyping::intersection($type1, $type2, $module1).type_), $type_result));
        if !$gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/subtyping-unittest.cc".p(), $n, $gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
pub(crate) use intersection_2;
