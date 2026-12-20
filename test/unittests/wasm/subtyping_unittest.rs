// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/subtyping-unittest.cc

use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_936b};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_ValueType;
use crate::lib::initializer_list::{initializer_list, initializer_list_pair_ValueType_bool};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::struct_types::{StructTypeBase_BuilderImpl_StructType_95ee, kComputeOffsets};
use crate::src::wasm::value_type::{
    GenericKind, IndependentHeapType, ModuleTypeIndex, Nullability, TypeIndex, ValueType, ValueTypeBase, generic_kind,
    kAnySubtype, kExact, kNoSuperType, kNonNullable, kNullable, kWasmAnyRef, kWasmAnyRef_, kWasmArrayRef,
    kWasmArrayRef_, kWasmBottom, kWasmBottom_, kWasmContRef, kWasmContRef_, kWasmEqRef, kWasmEqRef_, kWasmExnRef,
    kWasmExternRef, kWasmExternRef_, kWasmF64, kWasmFuncRef, kWasmFuncRef_, kWasmI31Ref, kWasmI31Ref_, kWasmI32,
    kWasmI64, kWasmNullContRef, kWasmNullContRef_, kWasmNullExnRef, kWasmNullExternRef, kWasmNullExternRef_,
    kWasmNullFuncRef, kWasmNullFuncRef_, kWasmNullRef, kWasmNullRef_, kWasmNullWaitqueueRef, kWasmNullWaitqueueRef_,
    kWasmRefI31, kWasmRefI31_, kWasmRefNone, kWasmRefNone_, kWasmRefNullExternString, kWasmRefNullExternString_,
    kWasmRefString, kWasmS128, kWasmSharedAnyRef, kWasmStringRef, kWasmStringViewIter, kWasmStringViewWtf16,
    kWasmStringViewWtf8, kWasmStructRef, kWasmStructRef_, kWasmTop, kWasmTop_, kWasmWaitqueueRef, kWasmWaitqueueRef_,
    ref_type_kind,
};
use crate::src::wasm::wasm_module::{WasmModule, WasmModuleSignatureStorage};
use crate::src::wasm::wasm_subtyping::{
    EquivalentTypes, EquivalentTypes_WasmModule_ptr, HeapTypesUnrelated, Intersection,
    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr, IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p, Union,
    ValidSubtypeDefinition,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmSubtypingTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTest_vtable {
    pub destroy: unsafe fn(*mut WasmSubtypingTest),
    pub delete: unsafe fn(*mut WasmSubtypingTest),
    pub SetUp: unsafe fn(*mut WasmSubtypingTest),
    pub TearDown: unsafe fn(*mut WasmSubtypingTest),
    pub TestBody: unsafe fn(*mut WasmSubtypingTest),
    pub Setup: unsafe fn(*mut WasmSubtypingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSubtypingTest_VTABLE: rt::Const<(rt::VTable<WasmSubtypingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmSubtypingTest_vtable {
            destroy: WasmSubtypingTest::dtor,
            delete: |p0| unsafe {
                WasmSubtypingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmSubtypingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WasmSubtypingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[inline]
pub unsafe fn refS(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::Ref_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kStruct)
}

#[inline]
pub unsafe fn refA(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::Ref_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kArray)
}

#[inline]
pub unsafe fn refF(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::Ref_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kFunction)
}

#[inline]
pub unsafe fn refC(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::Ref_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kCont)
}

#[inline]
pub unsafe fn refNullS(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::RefNull_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kStruct)
}

#[inline]
pub unsafe fn refNullA(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::RefNull_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kArray)
}

#[inline]
pub unsafe fn refNullF(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::RefNull_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kFunction)
}

#[inline]
pub unsafe fn refNullC(index: u32, shared: StrongAlias<SharedFlagTag, bool>) -> ValueType {
    ValueType::RefNull_ModuleTypeIndex(ModuleTypeIndex { base: TypeIndex { index } }, shared, ref_type_kind::kCont)
}

pub unsafe fn mut_(type_: ValueType) -> pair<ValueType, bool> {
    pair::<ValueType, bool>::__Cr_new_T_T_155_a811d(type_, true)
}

pub unsafe fn immut(type_: ValueType) -> pair<ValueType, bool> {
    pair::<ValueType, bool>::__Cr_new_T_T_155_a811d(type_, false)
}

pub unsafe fn DefineStruct(
    module: *mut WasmModule,
    fields: initializer_list_pair_ValueType_bool,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    in_singleton_rec_group: bool,
) {
    let mut builder = StructTypeBase_BuilderImpl_StructType_95ee::new_WasmModuleSignatureStorage_ptr(
        &raw mut (*module).signature_storage,
        fields.size() as u32,
        false,
        is_shared,
    );
    for field in rt::values(fields.begin(), fields.end()) {
        StructTypeBase_BuilderImpl_StructType_95ee::AddField(&raw mut builder, field.first, field.second, 0);
    }
    WasmModule::AddStructTypeForTesting(
        module,
        StructTypeBase_BuilderImpl_StructType_95ee::wasm_Build_ComputeOffsets_11f0c(&raw mut builder, kComputeOffsets),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        TypeCanonicalizer::AddRecursiveSingletonGroup(GetTypeCanonicalizer(), module);
    }
}

pub unsafe fn DefineArray(
    module: *mut WasmModule,
    mut element_type: pair<ValueType, bool>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    mut is_shared: StrongAlias<SharedFlagTag, bool>,
    in_singleton_rec_group: bool,
) {
    WasmModule::AddArrayTypeForTesting(
        module,
        WasmModuleSignatureStorage::New_ArrayType_d5cc(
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
        TypeCanonicalizer::AddRecursiveSingletonGroup(GetTypeCanonicalizer(), module);
    }
}

pub unsafe fn DefineSignature(
    module: *mut WasmModule,
    params: initializer_list<ValueType>,
    returns: initializer_list<ValueType>,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: StrongAlias<SharedFlagTag, bool>,
    in_singleton_rec_group: bool,
) {
    WasmModule::AddSignatureForTesting(
        module,
        Signature::<ValueType>::Build_WasmModuleSignatureStorage(&raw mut (*module).signature_storage, returns, params),
        supertype,
        is_final,
        is_shared,
    );
    if in_singleton_rec_group {
        TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 1);
    }
}

pub unsafe fn DefineCont(
    module: *mut WasmModule,
    mut cont: ModuleTypeIndex,
    supertype: ModuleTypeIndex,
    is_final: bool,
    is_shared: StrongAlias<SharedFlagTag, bool>,
) {
    WasmModule::AddContTypeForTesting(
        module,
        WasmModuleSignatureStorage::New(&raw mut (*module).signature_storage, &raw mut cont),
        supertype,
        is_final,
        is_shared,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTest_Subtyping_Test {
    pub base: WasmSubtypingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSubtypingTest_Subtyping_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSubtypingTest_Subtyping_Test),
    pub delete: unsafe fn(*mut WasmSubtypingTest_Subtyping_Test),
    pub SetUp: unsafe fn(*mut WasmSubtypingTest_Subtyping_Test),
    pub TearDown: unsafe fn(*mut WasmSubtypingTest_Subtyping_Test),
    pub TestBody: unsafe fn(*mut WasmSubtypingTest_Subtyping_Test),
    pub Setup: unsafe fn(*mut WasmSubtypingTest_Subtyping_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSubtypingTest_Subtyping_Test_VTABLE: rt::Const<(rt::VTable<WasmSubtypingTest_Subtyping_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmSubtypingTest_Subtyping_Test_vtable {
            destroy: WasmSubtypingTest_Subtyping_Test::dtor,
            delete: |p0| unsafe {
                WasmSubtypingTest_Subtyping_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmSubtypingTest_Subtyping_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmSubtypingTest_Subtyping_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(module1_, WasmModule);
        WasmModule::ctor(module1_);
        let _module1_ = rt::guard(module1_);
        rt::local!(module2_, WasmModule);
        WasmModule::ctor(module2_);
        let _module2_ = rt::guard(module2_);
        let module1 = module1_;
        let module2 = module2_;
        // Set up two identical modules.
        {
            let mut t_1 = rt::room!([*mut WasmModule; 2]);
            *(&raw mut t_1 as *mut *mut WasmModule) = module1;
            *(&raw mut t_1 as *mut *mut WasmModule).add(1) = module2;
            let range_1 =
                initializer_list::<*mut WasmModule> { __begin_: &raw mut t_1 as *const *mut WasmModule, __size_: 2 };
            for module in rt::values(range_1.begin(), range_1.end()) {
                // Three mutually recursive types.
                // 0
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 1
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 0 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 2
                DefineArray(
                    module,
                    immut(refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 3);
                // 3
                DefineArray(
                    module,
                    immut(refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                    ModuleTypeIndex { base: TypeIndex { index: 2 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 4
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(refA(3, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(kWasmF64.to_ValueType()),
                        ] as *const [pair<ValueType, bool>; 3]
                            as *const pair<ValueType, bool>,
                        __size_: 3,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 5
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 6
                DefineArray(
                    module,
                    mut_(kWasmI32.to_ValueType()),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 7
                DefineArray(
                    module,
                    immut(kWasmI32.to_ValueType()),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 8
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(8, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 9
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(8, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 8 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 10
                DefineSignature(
                    module,
                    initializer_list::<ValueType>::new(),
                    initializer_list::<ValueType>::new(),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 11
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 12
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType(), kWasmI32.to_ValueType()] as *const [ValueType; 2]
                            as *const ValueType,
                        __size_: 2,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 13
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 14
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 13 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 15
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 16
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[refS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 15 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 17
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // Rec. group.
                // 18
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 19
                DefineArray(
                    module,
                    mut_(refNullF(21, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 20
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 21
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 20 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 4);
                // Identical rec. group.
                // 22
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 23
                DefineArray(
                    module,
                    mut_(refNullF(25, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 24
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 25
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 24 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 4);
                // Nonidentical rec. group: the last function extends a type outside the
                // recursive group.
                // 26
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 17 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 27
                DefineArray(
                    module,
                    mut_(refNullF(29, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 28
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 29
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 20 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 4);
                // 30
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(kWasmI32.to_ValueType()),
                            immut(refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                        ] as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 18 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 31
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[
                            mut_(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))),
                            immut(kWasmS128.to_ValueType()),
                        ] as *const [pair<ValueType, bool>; 3]
                            as *const pair<ValueType, bool>,
                        __size_: 3,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 1 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // Final types
                // 32
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size_: 1,
                    },
                    kNoSuperType,
                    true,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 33
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType()), mut_(kWasmI64.to_ValueType())]
                            as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 32 } },
                    true,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 34
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size_: 1,
                    },
                    kNoSuperType,
                    true,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 35
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // Shared types.
                // 36
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 37
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType()), mut_(kWasmI64.to_ValueType())]
                            as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 36 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    true,
                );
                // 38
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
                    true,
                );
                // 39
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType()), mut_(kWasmI64.to_ValueType())]
                            as *const [pair<ValueType, bool>; 2]
                            as *const pair<ValueType, bool>,
                        __size_: 2,
                    },
                    ModuleTypeIndex { base: TypeIndex { index: 38 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
                    true,
                );
                // 40
                DefineStruct(
                    module,
                    initializer_list_pair_ValueType_bool {
                        __begin_: &[mut_(kWasmI32.to_ValueType())] as *const [pair<ValueType, bool>; 1]
                            as *const pair<ValueType, bool>,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
                    true,
                );
                // 41
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
                    true,
                );
                // Continuation types (switching group)
                // 42
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[refNullC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 43
                DefineSignature(
                    module,
                    initializer_list::<ValueType> {
                        __begin_: &[refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))]
                            as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    initializer_list::<ValueType> {
                        __begin_: &[kWasmI32.to_ValueType()] as *const [ValueType; 1] as *const ValueType,
                        __size_: 1,
                    },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    false,
                );
                // 44
                DefineCont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 42 } },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                // 45
                DefineCont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 43 } },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 4);
                // Continuation types, functions outside the group
                // 46
                DefineCont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 42 } },
                    kNoSuperType,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                // 47
                DefineCont(
                    module,
                    ModuleTypeIndex { base: TypeIndex { index: 43 } },
                    ModuleTypeIndex { base: TypeIndex { index: 45 } },
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                TypeCanonicalizer::AddRecursiveGroup_WasmModule_ptr(GetTypeCanonicalizer(), module, 2);
            }
        }
        // Value types are unrelated, except if they are equal.
        for subtype in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()) {
            for supertype in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"IsSubtypeOf(subtype, supertype, module1)".as_ptr(),
                        c"subtype == supertype".as_ptr(),
                        &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(subtype, supertype, module1),
                        &subtype.op_eq(supertype),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor(
                                t_4.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                298,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"IsSubtypeOf(subtype, supertype, module1, module2)".as_ptr(),
                        c"subtype == supertype".as_ptr(),
                        &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                            subtype, supertype, module1, module2,
                        ),
                        &subtype.op_eq(supertype),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                298,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
            }
        }
        // Value types are unrelated with reference types.
        for value_type in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()) {
            for ref_type in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            value_type, ref_type, module1,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_11, basic_string<i8>);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                305,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_11.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(value_type, ref_type, module1)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_11.live()
                                }),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                                value_type, ref_type, module1, module2,
                            ),
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_15, basic_string<i8>);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                305,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_15.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(value_type, ref_type, module1, module2)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_15.live()
                                }),
                            );
                            AssertHelper::op_assign(t_14.live(), a_13);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            ref_type, value_type, module1,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_16, Message);
                            rt::temp!(t_19, basic_string<i8>);
                            rt::temp!(t_18, AssertHelper);
                            Message::ctor(t_16.p());
                            let a_17 = t_16.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_18.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                306,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_19.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(ref_type, value_type, module1)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_19.live()
                                }),
                            );
                            AssertHelper::op_assign(t_18.live(), a_17);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                                ref_type, value_type, module1, module2,
                            ),
                        ),
                        expected_result: false,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_20, Message);
                            rt::temp!(t_23, basic_string<i8>);
                            rt::temp!(t_22, AssertHelper);
                            Message::ctor(t_20.p());
                            let a_21 = t_20.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_22.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                306,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_23.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(ref_type, value_type, module1, module2)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_23.live()
                                }),
                            );
                            AssertHelper::op_assign(t_22.live(), a_21);
                        }
                    }
                }
            }
        }
        for ref_type in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()) {
            let inexact_ref_type = ref_type.AsExact(kAnySubtype);
            let is_defined_func = inexact_ref_type
                .op_eq(refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || inexact_ref_type.op_eq(refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
            let is_defined_struct = inexact_ref_type
                .op_eq(refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || inexact_ref_type.op_eq(refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
            let is_defined_array = inexact_ref_type
                .op_eq(refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || inexact_ref_type.op_eq(refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
            let is_defined_cont = inexact_ref_type
                .op_eq(refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || inexact_ref_type.op_eq(refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
            let is_extern = kWasmExternRef.base.op_eq(ref_type)
                || kWasmNullExternRef.base.op_eq(ref_type)
                || kWasmRefNullExternString.base.op_eq(ref_type);
            let is_any_func =
                kWasmFuncRef.base.op_eq(ref_type) || kWasmNullFuncRef.base.op_eq(ref_type) || is_defined_func;
            let is_string_view = kWasmStringViewIter.base.op_eq(ref_type)
                || kWasmStringViewWtf8.base.op_eq(ref_type)
                || kWasmStringViewWtf16.base.op_eq(ref_type);
            let is_any_cont =
                kWasmContRef.base.op_eq(ref_type) || kWasmNullContRef.base.op_eq(ref_type) || is_defined_cont;
            let is_exn = kWasmExnRef.base.op_eq(ref_type) || kWasmNullExnRef.base.op_eq(ref_type);
            let is_waitqueue = kWasmWaitqueueRef.base.op_eq(ref_type) || kWasmNullWaitqueueRef.base.op_eq(ref_type);
            rt::local!(gtest_trace_335, ScopedTrace);
            {
                rt::temp!(t_25, basic_string<i8>);
                rt::temp!(t_24, basic_string<i8>);
                ScopedTrace::ctor_string_ref(
                    gtest_trace_335,
                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                    335,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_24.p(), c"ref_type: ".as_ptr(), {
                            ValueTypeBase::name(t_25.p(), &raw const ref_type.base);
                            t_25.live()
                        });
                        t_24.live()
                    },
                );
            }
            let _gtest_trace_335 = rt::guard(gtest_trace_335);
            // Concrete reference types, i31ref, structref and arrayref are subtypes
            // of eqref, externref/funcref/anyref/exnref/functions are not.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(&raw mut gtest_ar, c"IsSubtypeOf(ref_type, kWasmEqRef, module1)".as_ptr(), c"ref_type != kWasmAnyRef && !is_any_func && !is_extern && !is_string_view && ref_type != kWasmStringRef && !is_exn && !is_any_cont && !is_waitqueue".as_ptr(), &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(ref_type, kWasmEqRef.base.to_ValueType(), module1), &(!kWasmAnyRef.base.op_eq(ref_type) && !is_any_func && !is_extern && !is_string_view && !kWasmStringRef.base.op_eq(ref_type) && !is_exn && !is_any_cont && !is_waitqueue));
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_26, Message);
                        rt::temp!(t_28, AssertHelper);
                        Message::ctor(t_26.p());
                        let a_27 = t_26.live() as *const Message;
                        AssertHelper::ctor(
                            t_28.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            341,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_28.live(), a_27);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(&raw mut gtest_ar, c"IsSubtypeOf(ref_type, kWasmEqRef, module1, module2)".as_ptr(), c"ref_type != kWasmAnyRef && !is_any_func && !is_extern && !is_string_view && ref_type != kWasmStringRef && !is_exn && !is_any_cont && !is_waitqueue".as_ptr(), &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(ref_type, kWasmEqRef.base.to_ValueType(), module1, module2), &(!kWasmAnyRef.base.op_eq(ref_type) && !is_any_func && !is_extern && !is_string_view && !kWasmStringRef.base.op_eq(ref_type) && !is_exn && !is_any_cont && !is_waitqueue));
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_29, Message);
                        rt::temp!(t_31, AssertHelper);
                        Message::ctor(t_29.p());
                        let a_30 = t_29.live() as *const Message;
                        AssertHelper::ctor(
                            t_31.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            341,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_31.live(), a_30);
                    }
                }
            }
            // Struct types are subtypes of structref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmStructRef, module1)".as_ptr(),
                    c"ref_type == kWasmStructRef || ref_type == kWasmNullRef || is_defined_struct".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmStructRef.base.to_ValueType(),
                        module1,
                    ),
                    &(kWasmStructRef.base.op_eq(ref_type) || kWasmNullRef.base.op_eq(ref_type) || is_defined_struct),
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_32, Message);
                        rt::temp!(t_34, AssertHelper);
                        Message::ctor(t_32.p());
                        let a_33 = t_32.live() as *const Message;
                        AssertHelper::ctor(
                            t_34.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            345,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_34.live(), a_33);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmStructRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmStructRef || ref_type == kWasmNullRef || is_defined_struct".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmStructRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &(kWasmStructRef.base.op_eq(ref_type) || kWasmNullRef.base.op_eq(ref_type) || is_defined_struct),
                );
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            345,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
            // Array types are subtypes of arrayref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmArrayRef, module1)".as_ptr(),
                    c"ref_type == kWasmArrayRef || ref_type == kWasmNullRef || is_defined_array".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmArrayRef.base.to_ValueType(),
                        module1,
                    ),
                    &(kWasmArrayRef.base.op_eq(ref_type) || kWasmNullRef.base.op_eq(ref_type) || is_defined_array),
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_38, Message);
                        rt::temp!(t_40, AssertHelper);
                        Message::ctor(t_38.p());
                        let a_39 = t_38.live() as *const Message;
                        AssertHelper::ctor(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmArrayRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmArrayRef || ref_type == kWasmNullRef || is_defined_array".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmArrayRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &(kWasmArrayRef.base.op_eq(ref_type) || kWasmNullRef.base.op_eq(ref_type) || is_defined_array),
                );
                let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            // Functions are subtypes of funcref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmFuncRef, module1)".as_ptr(),
                    c"is_any_func".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmFuncRef.base.to_ValueType(),
                        module1,
                    ),
                    &raw const is_any_func,
                );
                let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_44, Message);
                        rt::temp!(t_46, AssertHelper);
                        Message::ctor(t_44.p());
                        let a_45 = t_44.live() as *const Message;
                        AssertHelper::ctor(
                            t_46.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            351,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_46.live(), a_45);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmFuncRef, module1, module2)".as_ptr(),
                    c"is_any_func".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmFuncRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &raw const is_any_func,
                );
                let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_47, Message);
                        rt::temp!(t_49, AssertHelper);
                        Message::ctor(t_47.p());
                        let a_48 = t_47.live() as *const Message;
                        AssertHelper::ctor(
                            t_49.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            351,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_49.live(), a_48);
                    }
                }
            }
            // Each reference type is a subtype of itself.
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type, ref_type, module1,
                    )),
                    expected_result: true,
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_50, Message);
                        rt::temp!(t_53, basic_string<i8>);
                        rt::temp!(t_52, AssertHelper);
                        Message::ctor(t_50.p());
                        let a_51 = t_50.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_52.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                __size_: 47,
                                _of: std::marker::PhantomData,
                            },
                            353,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_53.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsSubtypeOf(ref_type, ref_type, module1)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_53.live()
                            }),
                        );
                        AssertHelper::op_assign(t_52.live(), a_51);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                            ref_type, ref_type, module1, module2,
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_54, Message);
                        rt::temp!(t_57, basic_string<i8>);
                        rt::temp!(t_56, AssertHelper);
                        Message::ctor(t_54.p());
                        let a_55 = t_54.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_56.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                __size_: 47,
                                _of: std::marker::PhantomData,
                            },
                            353,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_57.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"IsSubtypeOf(ref_type, ref_type, module1, module2)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_57.live()
                            }),
                        );
                        AssertHelper::op_assign(t_56.live(), a_55);
                    }
                }
            }
            // Each non-func, non-extern, non-exn, non-waitqueue, non-string-view,
            // non-cont reference type is a subtype of anyref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmAnyRef, module1)".as_ptr(),
                    c"!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont"
                        .as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(ref_type, kWasmAnyRef.base.to_ValueType(), module1),
                    &(!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_58, Message);
                        rt::temp!(t_60, AssertHelper);
                        Message::ctor(t_58.p());
                        let a_59 = t_58.live() as *const Message;
                        AssertHelper::ctor(
                            t_60.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_60.live(), a_59);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmAnyRef, module1, module2)".as_ptr(),
                    c"!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont"
                        .as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmAnyRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &(!is_any_func && !is_extern && !is_exn && !is_waitqueue && !is_string_view && !is_any_cont),
                );
                let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
            // Only anyref is a supertype of anyref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmAnyRef, ref_type, module1)".as_ptr(),
                    c"ref_type == kWasmAnyRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(kWasmAnyRef.base.to_ValueType(), ref_type, module1),
                    &kWasmAnyRef.base.op_eq(ref_type),
                );
                let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_64, Message);
                        rt::temp!(t_66, AssertHelper);
                        Message::ctor(t_64.p());
                        let a_65 = t_64.live() as *const Message;
                        AssertHelper::ctor(
                            t_66.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            360,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_66.live(), a_65);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmAnyRef, ref_type, module1, module2)".as_ptr(),
                    c"ref_type == kWasmAnyRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kWasmAnyRef.base.to_ValueType(),
                        ref_type,
                        module1,
                        module2,
                    ),
                    &kWasmAnyRef.base.op_eq(ref_type),
                );
                let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_67, Message);
                        rt::temp!(t_69, AssertHelper);
                        Message::ctor(t_67.p());
                        let a_68 = t_67.live() as *const Message;
                        AssertHelper::ctor(
                            t_69.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            360,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_69.live(), a_68);
                    }
                }
            }
            // Only externref and nullexternref are subtypes of externref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmExternRef, module1)".as_ptr(),
                    c"is_extern".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmExternRef.base.to_ValueType(),
                        module1,
                    ),
                    &raw const is_extern,
                );
                let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_70, Message);
                        rt::temp!(t_72, AssertHelper);
                        Message::ctor(t_70.p());
                        let a_71 = t_70.live() as *const Message;
                        AssertHelper::ctor(
                            t_72.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            362,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_72.live(), a_71);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmExternRef, module1, module2)".as_ptr(),
                    c"is_extern".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmExternRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &raw const is_extern,
                );
                let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_73, Message);
                        rt::temp!(t_75, AssertHelper);
                        Message::ctor(t_73.p());
                        let a_74 = t_73.live() as *const Message;
                        AssertHelper::ctor(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            362,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
            // Only nullexternref is a subtype of nullexternref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullExternRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullExternRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmNullExternRef.base.to_ValueType(),
                        module1,
                    ),
                    &kWasmNullExternRef.base.op_eq(ref_type),
                );
                let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_76, Message);
                        rt::temp!(t_78, AssertHelper);
                        Message::ctor(t_76.p());
                        let a_77 = t_76.live() as *const Message;
                        AssertHelper::ctor(
                            t_78.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            364,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_78.live(), a_77);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullExternRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullExternRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmNullExternRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &kWasmNullExternRef.base.op_eq(ref_type),
                );
                let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_79, Message);
                        rt::temp!(t_81, AssertHelper);
                        Message::ctor(t_79.p());
                        let a_80 = t_79.live() as *const Message;
                        AssertHelper::ctor(
                            t_81.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            364,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_81.live(), a_80);
                    }
                }
            }
            // Each nullable non-func, non-extern reference type is a supertype of
            // nullref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullRef, ref_type, module1)".as_ptr(),
                    c"ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue"
                        .as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        kWasmNullRef.base.to_ValueType(),
                        ref_type,
                        module1,
                    ),
                    &(ref_type.base.is_nullable()
                        && !is_any_func
                        && !is_extern
                        && !is_exn
                        && !is_any_cont
                        && !is_waitqueue),
                );
                let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_82, Message);
                        rt::temp!(t_84, AssertHelper);
                        Message::ctor(t_82.p());
                        let a_83 = t_82.live() as *const Message;
                        AssertHelper::ctor(
                            t_84.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_84.live(), a_83);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullRef, ref_type, module1, module2)".as_ptr(),
                    c"ref_type.is_nullable() && !is_any_func && !is_extern && !is_exn && !is_any_cont && !is_waitqueue"
                        .as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kWasmNullRef.base.to_ValueType(),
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
                let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_85, Message);
                        rt::temp!(t_87, AssertHelper);
                        Message::ctor(t_85.p());
                        let a_86 = t_85.live() as *const Message;
                        AssertHelper::ctor(
                            t_87.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            369,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_87.live(), a_86);
                    }
                }
            }
            // Only nullref is a subtype of nullref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmNullRef.base.to_ValueType(),
                        module1,
                    ),
                    &kWasmNullRef.base.op_eq(ref_type),
                );
                let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_88, Message);
                        rt::temp!(t_90, AssertHelper);
                        Message::ctor(t_88.p());
                        let a_89 = t_88.live() as *const Message;
                        AssertHelper::ctor(
                            t_90.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            371,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_90.live(), a_89);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmNullRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &kWasmNullRef.base.op_eq(ref_type),
                );
                let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_91, Message);
                        rt::temp!(t_93, AssertHelper);
                        Message::ctor(t_91.p());
                        let a_92 = t_91.live() as *const Message;
                        AssertHelper::ctor(
                            t_93.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            371,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_93.live(), a_92);
                    }
                }
            }
            // Only nullable funcs are supertypes of nofunc.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullFuncRef, ref_type, module1)".as_ptr(),
                    c"ref_type.is_nullable() && is_any_func".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        kWasmNullFuncRef.base.to_ValueType(),
                        ref_type,
                        module1,
                    ),
                    &(ref_type.base.is_nullable() && is_any_func),
                );
                let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_94, Message);
                        rt::temp!(t_96, AssertHelper);
                        Message::ctor(t_94.p());
                        let a_95 = t_94.live() as *const Message;
                        AssertHelper::ctor(
                            t_96.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            374,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_96.live(), a_95);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(kWasmNullFuncRef, ref_type, module1, module2)".as_ptr(),
                    c"ref_type.is_nullable() && is_any_func".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kWasmNullFuncRef.base.to_ValueType(),
                        ref_type,
                        module1,
                        module2,
                    ),
                    &(ref_type.base.is_nullable() && is_any_func),
                );
                let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_97, Message);
                        rt::temp!(t_99, AssertHelper);
                        Message::ctor(t_97.p());
                        let a_98 = t_97.live() as *const Message;
                        AssertHelper::ctor(
                            t_99.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            374,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_99.live(), a_98);
                    }
                }
            }
            // Only nullfuncref is a subtype of nullfuncref.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullFuncRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullFuncRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmNullFuncRef.base.to_ValueType(),
                        module1,
                    ),
                    &kWasmNullFuncRef.base.op_eq(ref_type),
                );
                let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_100, Message);
                        rt::temp!(t_102, AssertHelper);
                        Message::ctor(t_100.p());
                        let a_101 = t_100.live() as *const Message;
                        AssertHelper::ctor(
                            t_102.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            376,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_102.live(), a_101);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullFuncRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullFuncRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmNullFuncRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &kWasmNullFuncRef.base.op_eq(ref_type),
                );
                let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_103, Message);
                        rt::temp!(t_105, AssertHelper);
                        Message::ctor(t_103.p());
                        let a_104 = t_103.live() as *const Message;
                        AssertHelper::ctor(
                            t_105.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            376,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_105.live(), a_104);
                    }
                }
            }
            // Only waitqueue and nullwaitqueue are subtypes of waitqueue.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmWaitqueueRef, module1)".as_ptr(),
                    c"is_waitqueue".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmWaitqueueRef.base.to_ValueType(),
                        module1,
                    ),
                    &raw const is_waitqueue,
                );
                let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_106, Message);
                        rt::temp!(t_108, AssertHelper);
                        Message::ctor(t_106.p());
                        let a_107 = t_106.live() as *const Message;
                        AssertHelper::ctor(
                            t_108.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            378,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_108.live(), a_107);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmWaitqueueRef, module1, module2)".as_ptr(),
                    c"is_waitqueue".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmWaitqueueRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &raw const is_waitqueue,
                );
                let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_109, Message);
                        rt::temp!(t_111, AssertHelper);
                        Message::ctor(t_109.p());
                        let a_110 = t_109.live() as *const Message;
                        AssertHelper::ctor(
                            t_111.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            378,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_111.live(), a_110);
                    }
                }
            }
            // Only nullwaitqueue is a subtype of nullwaitqueue.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullWaitqueueRef, module1)".as_ptr(),
                    c"ref_type == kWasmNullWaitqueueRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                        ref_type,
                        kWasmNullWaitqueueRef.base.to_ValueType(),
                        module1,
                    ),
                    &kWasmNullWaitqueueRef.base.op_eq(ref_type),
                );
                let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_112, Message);
                        rt::temp!(t_114, AssertHelper);
                        Message::ctor(t_112.p());
                        let a_113 = t_112.live() as *const Message;
                        AssertHelper::ctor(
                            t_114.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            381,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_114.live(), a_113);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_bool_bool(
                    &raw mut gtest_ar,
                    c"IsSubtypeOf(ref_type, kWasmNullWaitqueueRef, module1, module2)".as_ptr(),
                    c"ref_type == kWasmNullWaitqueueRef".as_ptr(),
                    &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        ref_type,
                        kWasmNullWaitqueueRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                    &kWasmNullWaitqueueRef.base.op_eq(ref_type),
                );
                let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_115, Message);
                        rt::temp!(t_117, AssertHelper);
                        Message::ctor(t_115.p());
                        let a_116 = t_115.live() as *const Message;
                        AssertHelper::ctor(
                            t_117.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            381,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_117.live(), a_116);
                    }
                }
            }
            // Make sure symmetric relations are symmetric.
            for ref_type2 in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()) {
                if ref_type.op_eq(ref_type2) {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                                ref_type, ref_type2, module2, module1,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_118, Message);
                                rt::temp!(t_121, basic_string<i8>);
                                rt::temp!(t_120, AssertHelper);
                                Message::ctor(t_118.p());
                                let a_119 = t_118.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_120.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size_: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    386,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_121.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type, ref_type2, module2, module1)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_121.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_120.live(), a_119);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                                ref_type2, ref_type, module1, module2,
                            )),
                            expected_result: true,
                        };
                        let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_122, Message);
                                rt::temp!(t_125, basic_string<i8>);
                                rt::temp!(t_124, AssertHelper);
                                Message::ctor(t_122.p());
                                let a_123 = t_122.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_124.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size_: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    387,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_125.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type2, ref_type, module1, module2)".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_125.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_124.live(), a_123);
                            }
                        }
                    }
                } else {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                                ref_type, ref_type2, module2, module1,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_126, Message);
                                rt::temp!(t_129, basic_string<i8>);
                                rt::temp!(t_128, AssertHelper);
                                Message::ctor(t_126.p());
                                let a_127 = t_126.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_128.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size_: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    389,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_129.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type, ref_type2, module2, module1)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_129.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_128.live(), a_127);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                                ref_type2, ref_type, module1, module2,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_130, Message);
                                rt::temp!(t_133, basic_string<i8>);
                                rt::temp!(t_132, AssertHelper);
                                Message::ctor(t_130.p());
                                let a_131 = t_130.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_132.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size_: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    390,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_133.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"EquivalentTypes(ref_type2, ref_type, module1, module2)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_133.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_132.live(), a_131);
                            }
                        }
                    }
                }
            }
        }
        // The rest of ref. types are unrelated.
        {
            let mut t_134 = rt::room!([IndependentHeapType; 4]);
            *(&raw mut t_134 as *mut IndependentHeapType) = kWasmFuncRef;
            *(&raw mut t_134 as *mut IndependentHeapType).add(1) = kWasmI31Ref;
            *(&raw mut t_134 as *mut IndependentHeapType).add(2) = kWasmArrayRef;
            *(&raw mut t_134 as *mut IndependentHeapType).add(3) = kWasmExnRef;
            let range_8 = initializer_list::<IndependentHeapType> {
                __begin_: &raw mut t_134 as *const IndependentHeapType,
                __size_: 4,
            };
            for at_8 in rt::each(range_8.begin(), range_8.end()) {
                let type_1 = (*at_8).base.to_ValueType();
                {
                    let mut t_135 = rt::room!([IndependentHeapType; 4]);
                    *(&raw mut t_135 as *mut IndependentHeapType) = kWasmFuncRef;
                    *(&raw mut t_135 as *mut IndependentHeapType).add(1) = kWasmI31Ref;
                    *(&raw mut t_135 as *mut IndependentHeapType).add(2) = kWasmArrayRef;
                    *(&raw mut t_135 as *mut IndependentHeapType).add(3) = kWasmExnRef;
                    let range_9 = initializer_list::<IndependentHeapType> {
                        __begin_: &raw mut t_135 as *const IndependentHeapType,
                        __size_: 4,
                    };
                    for at_9 in rt::each(range_9.begin(), range_9.end()) {
                        let type_2 = (*at_9).base.to_ValueType();
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_bool_bool(
                                &raw mut gtest_ar,
                                c"IsSubtypeOf(type_1, type_2, module1)".as_ptr(),
                                c"type_1 == type_2".as_ptr(),
                                &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_1, type_2, module1),
                                &type_1.op_eq(type_2),
                            );
                            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_136, Message);
                                    rt::temp!(t_138, AssertHelper);
                                    Message::ctor(t_136.p());
                                    let a_137 = t_136.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_138.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        400,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_138.live(), a_137);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_bool_bool(
                                &raw mut gtest_ar,
                                c"IsSubtypeOf(type_1, type_2, module1, module2)".as_ptr(),
                                c"type_1 == type_2".as_ptr(),
                                &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                                    type_1, type_2, module1, module2,
                                ),
                                &type_1.op_eq(type_2),
                            );
                            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_139, Message);
                                    rt::temp!(t_141, AssertHelper);
                                    Message::ctor(t_139.p());
                                    let a_140 = t_139.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_141.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        400,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_141.live(), a_140);
                                }
                            }
                        }
                    }
                }
            }
        }
        // Unrelated refs are unrelated.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_142, Message);
                    rt::temp!(t_145, basic_string<i8>);
                    rt::temp!(t_144, AssertHelper);
                    Message::ctor(t_142.p());
                    let a_143 = t_142.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_144.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        405,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_145.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(0).ref_index(), refA(2).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_145.live()
                        }),
                    );
                    AssertHelper::op_assign(t_144.live(), a_143);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refNullA(3, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refNullS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_146, Message);
                    rt::temp!(t_149, basic_string<i8>);
                    rt::temp!(t_148, AssertHelper);
                    Message::ctor(t_146.p());
                    let a_147 = t_146.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_148.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        406,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_149.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refNullA(3).ref_index(), refNullS(1).ref_index(), module1)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_149.live()
                        }),
                    );
                    AssertHelper::op_assign(t_148.live(), a_147);
                }
            }
        }
        // ref is a subtype of ref null for the same struct/array.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_150, Message);
                    rt::temp!(t_153, basic_string<i8>);
                    rt::temp!(t_152, AssertHelper);
                    Message::ctor(t_150.p());
                    let a_151 = t_150.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_152.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_153.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(0).ref_index(), refNullS(0).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_153.live()
                        }),
                    );
                    AssertHelper::op_assign(t_152.live(), a_151);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_157, basic_string<i8>);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_157.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), refNullS(0), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_157.live()
                        }),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_158, Message);
                    rt::temp!(t_161, basic_string<i8>);
                    rt::temp!(t_160, AssertHelper);
                    Message::ctor(t_158.p());
                    let a_159 = t_158.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_160.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        408,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_161.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), refNullS(0), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_161.live()
                        }),
                    );
                    AssertHelper::op_assign(t_160.live(), a_159);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_162, Message);
                    rt::temp!(t_165, basic_string<i8>);
                    rt::temp!(t_164, AssertHelper);
                    Message::ctor(t_162.p());
                    let a_163 = t_162.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_164.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_165.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(2).ref_index(), refNullA(2).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_165.live()
                        }),
                    );
                    AssertHelper::op_assign(t_164.live(), a_163);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_166, Message);
                    rt::temp!(t_169, basic_string<i8>);
                    rt::temp!(t_168, AssertHelper);
                    Message::ctor(t_166.p());
                    let a_167 = t_166.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_169.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), refNullA(2), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_169.live()
                        }),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_170, Message);
                    rt::temp!(t_173, basic_string<i8>);
                    rt::temp!(t_172, AssertHelper);
                    Message::ctor(t_170.p());
                    let a_171 = t_170.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_172.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        409,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_173.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), refNullA(2), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_173.live()
                        }),
                    );
                    AssertHelper::op_assign(t_172.live(), a_171);
                }
            }
        }
        // ref null is not a subtype of ref for the same struct/array.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_174, Message);
                    rt::temp!(t_177, basic_string<i8>);
                    rt::temp!(t_176, AssertHelper);
                    Message::ctor(t_174.p());
                    let a_175 = t_174.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_176.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        411,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_177.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(0), refS(0), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_177.live()
                        }),
                    );
                    AssertHelper::op_assign(t_176.live(), a_175);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_178, Message);
                    rt::temp!(t_181, basic_string<i8>);
                    rt::temp!(t_180, AssertHelper);
                    Message::ctor(t_178.p());
                    let a_179 = t_178.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_180.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        411,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_181.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(0), refS(0), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_181.live()
                        }),
                    );
                    AssertHelper::op_assign(t_180.live(), a_179);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_182, Message);
                    rt::temp!(t_185, basic_string<i8>);
                    rt::temp!(t_184, AssertHelper);
                    Message::ctor(t_182.p());
                    let a_183 = t_182.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_184.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        412,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_185.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullA(2), refA(2), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_185.live()
                        }),
                    );
                    AssertHelper::op_assign(t_184.live(), a_183);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_186, Message);
                    rt::temp!(t_189, basic_string<i8>);
                    rt::temp!(t_188, AssertHelper);
                    Message::ctor(t_186.p());
                    let a_187 = t_186.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_188.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        412,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_189.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullA(2), refA(2), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_189.live()
                        }),
                    );
                    AssertHelper::op_assign(t_188.live(), a_187);
                }
            }
        }
        // ref is a subtype of ref null if the same is true for the underlying
        // structs/arrays.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refA(3, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_190, Message);
                    rt::temp!(t_193, basic_string<i8>);
                    rt::temp!(t_192, AssertHelper);
                    Message::ctor(t_190.p());
                    let a_191 = t_190.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_192.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_193.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(3).ref_index(), refNullA(2).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_193.live()
                        }),
                    );
                    AssertHelper::op_assign(t_192.live(), a_191);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refA(3, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_194, Message);
                    rt::temp!(t_197, basic_string<i8>);
                    rt::temp!(t_196, AssertHelper);
                    Message::ctor(t_194.p());
                    let a_195 = t_194.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_196.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_197.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(3), refNullA(2), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_197.live()
                        }),
                    );
                    AssertHelper::op_assign(t_196.live(), a_195);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refA(3, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_198, Message);
                    rt::temp!(t_201, basic_string<i8>);
                    rt::temp!(t_200, AssertHelper);
                    Message::ctor(t_198.p());
                    let a_199 = t_198.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_200.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_201.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(3), refNullA(2), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_201.live()
                        }),
                    );
                    AssertHelper::op_assign(t_200.live(), a_199);
                }
            }
        }
        // Prefix subtyping for structs.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_202, Message);
                    rt::temp!(t_205, basic_string<i8>);
                    rt::temp!(t_204, AssertHelper);
                    Message::ctor(t_202.p());
                    let a_203 = t_202.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_204.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_205.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refNullS(4).ref_index(), refNullS(0).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_205.live()
                        }),
                    );
                    AssertHelper::op_assign(t_204.live(), a_203);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_206, Message);
                    rt::temp!(t_209, basic_string<i8>);
                    rt::temp!(t_208, AssertHelper);
                    Message::ctor(t_206.p());
                    let a_207 = t_206.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_208.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_209.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(0), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_209.live()
                        }),
                    );
                    AssertHelper::op_assign(t_208.live(), a_207);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_210, Message);
                    rt::temp!(t_213, basic_string<i8>);
                    rt::temp!(t_212, AssertHelper);
                    Message::ctor(t_210.p());
                    let a_211 = t_210.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_212.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_213.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(0), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_213.live()
                        }),
                    );
                    AssertHelper::op_assign(t_212.live(), a_211);
                }
            }
        }
        // Mutable fields are invariant.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(5, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_214, Message);
                    rt::temp!(t_217, basic_string<i8>);
                    rt::temp!(t_216, AssertHelper);
                    Message::ctor(t_214.p());
                    let a_215 = t_214.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_216.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_217.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(0).ref_index(), refS(5).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_217.live()
                        }),
                    );
                    AssertHelper::op_assign(t_216.live(), a_215);
                }
            }
        }
        // Immutable fields are covariant.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_218, Message);
                    rt::temp!(t_221, basic_string<i8>);
                    rt::temp!(t_220, AssertHelper);
                    Message::ctor(t_218.p());
                    let a_219 = t_218.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_220.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        421,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_221.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(1).ref_index(), refS(0).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_221.live()
                        }),
                    );
                    AssertHelper::op_assign(t_220.live(), a_219);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_222, Message);
                    rt::temp!(t_225, basic_string<i8>);
                    rt::temp!(t_224, AssertHelper);
                    Message::ctor(t_222.p());
                    let a_223 = t_222.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_224.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        421,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_225.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(1), refS(0), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_225.live()
                        }),
                    );
                    AssertHelper::op_assign(t_224.live(), a_223);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_226, Message);
                    rt::temp!(t_229, basic_string<i8>);
                    rt::temp!(t_228, AssertHelper);
                    Message::ctor(t_226.p());
                    let a_227 = t_226.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_228.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        421,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_229.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(1), refS(0), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_229.live()
                        }),
                    );
                    AssertHelper::op_assign(t_228.live(), a_227);
                }
            }
        }
        // Prefix subtyping + immutable field covariance for structs.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refNullS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__33 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_230, Message);
                    rt::temp!(t_233, basic_string<i8>);
                    rt::temp!(t_232, AssertHelper);
                    Message::ctor(t_230.p());
                    let a_231 = t_230.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_232.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        423,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_233.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refNullS(4).ref_index(), refNullS(1).ref_index(), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_233.live()
                        }),
                    );
                    AssertHelper::op_assign(t_232.live(), a_231);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__34 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_234, Message);
                    rt::temp!(t_237, basic_string<i8>);
                    rt::temp!(t_236, AssertHelper);
                    Message::ctor(t_234.p());
                    let a_235 = t_234.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_236.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        423,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_237.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(1), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_237.live()
                        }),
                    );
                    AssertHelper::op_assign(t_236.live(), a_235);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refNullS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__35 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_238, Message);
                    rt::temp!(t_241, basic_string<i8>);
                    rt::temp!(t_240, AssertHelper);
                    Message::ctor(t_238.p());
                    let a_239 = t_238.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_240.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        423,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_241.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refNullS(4), refNullS(1), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_241.live()
                        }),
                    );
                    AssertHelper::op_assign(t_240.live(), a_239);
                }
            }
        }
        // No subtyping between mutable/immutable fields.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refA(7, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refA(6, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__36 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_242, Message);
                    rt::temp!(t_245, basic_string<i8>);
                    rt::temp!(t_244, AssertHelper);
                    Message::ctor(t_242.p());
                    let a_243 = t_242.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_244.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        425,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_245.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(7).ref_index(), refA(6).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_245.live()
                        }),
                    );
                    AssertHelper::op_assign(t_244.live(), a_243);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refA(6, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refA(7, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__37 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_246, Message);
                    rt::temp!(t_249, basic_string<i8>);
                    rt::temp!(t_248, AssertHelper);
                    Message::ctor(t_246.p());
                    let a_247 = t_246.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_248.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        426,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_249.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refA(6).ref_index(), refA(7).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_249.live()
                        }),
                    );
                    AssertHelper::op_assign(t_248.live(), a_247);
                }
            }
        }
        // Recursive types.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(9, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(8, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__38 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_250, Message);
                    rt::temp!(t_253, basic_string<i8>);
                    rt::temp!(t_252, AssertHelper);
                    Message::ctor(t_250.p());
                    let a_251 = t_250.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_252.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_253.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(9).ref_index(), refS(8).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_253.live()
                        }),
                    );
                    AssertHelper::op_assign(t_252.live(), a_251);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(9, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(8, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__39 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_254, Message);
                    rt::temp!(t_257, basic_string<i8>);
                    rt::temp!(t_256, AssertHelper);
                    Message::ctor(t_254.p());
                    let a_255 = t_254.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_256.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_257.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(9), refS(8), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_257.live()
                        }),
                    );
                    AssertHelper::op_assign(t_256.live(), a_255);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(9, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refS(8, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__40 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_258, Message);
                    rt::temp!(t_261, basic_string<i8>);
                    rt::temp!(t_260, AssertHelper);
                    Message::ctor(t_258.p());
                    let a_259 = t_258.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_260.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        428,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_261.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(9), refS(8), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_261.live()
                        }),
                    );
                    AssertHelper::op_assign(t_260.live(), a_259);
                }
            }
        }
        // Function subtyping;
        // Unrelated function types are unrelated.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__41 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_262, Message);
                    rt::temp!(t_265, basic_string<i8>);
                    rt::temp!(t_264, AssertHelper);
                    Message::ctor(t_262.p());
                    let a_263 = t_262.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_264.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        432,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_265.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(10).ref_index(), refF(11).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_265.live()
                        }),
                    );
                    AssertHelper::op_assign(t_264.live(), a_263);
                }
            }
        }
        // Function type with different parameter counts are unrelated.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refF(12, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__42 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_266, Message);
                    rt::temp!(t_269, basic_string<i8>);
                    rt::temp!(t_268, AssertHelper);
                    Message::ctor(t_266.p());
                    let a_267 = t_266.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_268.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        434,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_269.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(12).ref_index(), refF(11).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_269.live()
                        }),
                    );
                    AssertHelper::op_assign(t_268.live(), a_267);
                }
            }
        }
        // Parameter contravariance holds.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refF(14, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refF(13, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__43 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_270, Message);
                    rt::temp!(t_273, basic_string<i8>);
                    rt::temp!(t_272, AssertHelper);
                    Message::ctor(t_270.p());
                    let a_271 = t_270.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_272.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_273.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(14).ref_index(), refF(13).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_273.live()
                        }),
                    );
                    AssertHelper::op_assign(t_272.live(), a_271);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(14, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refF(13, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__44 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_274, Message);
                    rt::temp!(t_277, basic_string<i8>);
                    rt::temp!(t_276, AssertHelper);
                    Message::ctor(t_274.p());
                    let a_275 = t_274.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_276.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_277.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(14), refF(13), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_277.live()
                        }),
                    );
                    AssertHelper::op_assign(t_276.live(), a_275);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(14, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refF(13, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__45 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_278, Message);
                    rt::temp!(t_281, basic_string<i8>);
                    rt::temp!(t_280, AssertHelper);
                    Message::ctor(t_278.p());
                    let a_279 = t_278.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_280.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        436,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_281.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(14), refF(13), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_281.live()
                        }),
                    );
                    AssertHelper::op_assign(t_280.live(), a_279);
                }
            }
        }
        // Return type covariance holds.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refF(16, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refF(15, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__46 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_282, Message);
                    rt::temp!(t_285, basic_string<i8>);
                    rt::temp!(t_284, AssertHelper);
                    Message::ctor(t_282.p());
                    let a_283 = t_282.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_284.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_285.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(16).ref_index(), refF(15).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_285.live()
                        }),
                    );
                    AssertHelper::op_assign(t_284.live(), a_283);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(16, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refF(15, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__47 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_286, Message);
                    rt::temp!(t_289, basic_string<i8>);
                    rt::temp!(t_288, AssertHelper);
                    Message::ctor(t_286.p());
                    let a_287 = t_286.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_288.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_289.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(16), refF(15), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_289.live()
                        }),
                    );
                    AssertHelper::op_assign(t_288.live(), a_287);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(16, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refF(15, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__48 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_290, Message);
                    rt::temp!(t_293, basic_string<i8>);
                    rt::temp!(t_292, AssertHelper);
                    Message::ctor(t_290.p());
                    let a_291 = t_290.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_292.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        438,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_293.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(16), refF(15), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_293.live()
                        }),
                    );
                    AssertHelper::op_assign(t_292.live(), a_291);
                }
            }
        }
        // Identical types are subtype-related.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__49 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_294, Message);
                    rt::temp!(t_297, basic_string<i8>);
                    rt::temp!(t_296, AssertHelper);
                    Message::ctor(t_294.p());
                    let a_295 = t_294.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_296.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_297.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(10).ref_index(), refF(10).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_297.live()
                        }),
                    );
                    AssertHelper::op_assign(t_296.live(), a_295);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__50 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_298, Message);
                    rt::temp!(t_301, basic_string<i8>);
                    rt::temp!(t_300, AssertHelper);
                    Message::ctor(t_298.p());
                    let a_299 = t_298.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_300.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_301.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), refF(10), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_301.live()
                        }),
                    );
                    AssertHelper::op_assign(t_300.live(), a_299);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__51 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_302, Message);
                    rt::temp!(t_305, basic_string<i8>);
                    rt::temp!(t_304, AssertHelper);
                    Message::ctor(t_302.p());
                    let a_303 = t_302.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_304.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        440,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_305.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), refF(10), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_305.live()
                        }),
                    );
                    AssertHelper::op_assign(t_304.live(), a_303);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__52 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_306, Message);
                    rt::temp!(t_309, basic_string<i8>);
                    rt::temp!(t_308, AssertHelper);
                    Message::ctor(t_306.p());
                    let a_307 = t_306.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_308.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_309.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refF(11).ref_index(), refF(11).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_309.live()
                        }),
                    );
                    AssertHelper::op_assign(t_308.live(), a_307);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__53 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_310, Message);
                    rt::temp!(t_313, basic_string<i8>);
                    rt::temp!(t_312, AssertHelper);
                    Message::ctor(t_310.p());
                    let a_311 = t_310.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_312.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_313.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(11), refF(11), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_313.live()
                        }),
                    );
                    AssertHelper::op_assign(t_312.live(), a_311);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__54 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_314, Message);
                    rt::temp!(t_317, basic_string<i8>);
                    rt::temp!(t_316, AssertHelper);
                    Message::ctor(t_314.p());
                    let a_315 = t_314.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_316.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        441,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_317.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(11), refF(11), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_317.live()
                        }),
                    );
                    AssertHelper::op_assign(t_316.live(), a_315);
                }
            }
        }
        // Continuation subtyping:
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__55 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_318, Message);
                    rt::temp!(t_321, basic_string<i8>);
                    rt::temp!(t_320, AssertHelper);
                    Message::ctor(t_318.p());
                    let a_319 = t_318.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_320.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_321.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(44).ref_index(), refC(44).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_321.live()
                        }),
                    );
                    AssertHelper::op_assign(t_320.live(), a_319);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__56 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_322, Message);
                    rt::temp!(t_325, basic_string<i8>);
                    rt::temp!(t_324, AssertHelper);
                    Message::ctor(t_322.p());
                    let a_323 = t_322.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_324.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_325.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(44), refC(44), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_325.live()
                        }),
                    );
                    AssertHelper::op_assign(t_324.live(), a_323);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__57 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_326, Message);
                    rt::temp!(t_329, basic_string<i8>);
                    rt::temp!(t_328, AssertHelper);
                    Message::ctor(t_326.p());
                    let a_327 = t_326.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_328.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        444,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_329.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(44), refC(44), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_329.live()
                        }),
                    );
                    AssertHelper::op_assign(t_328.live(), a_327);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__58 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_330, Message);
                    rt::temp!(t_333, basic_string<i8>);
                    rt::temp!(t_332, AssertHelper);
                    Message::ctor(t_330.p());
                    let a_331 = t_330.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_332.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        445,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_333.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(44).ref_index(), refC(45).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_333.live()
                        }),
                    );
                    AssertHelper::op_assign(t_332.live(), a_331);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__59 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_334, Message);
                    rt::temp!(t_337, basic_string<i8>);
                    rt::temp!(t_336, AssertHelper);
                    Message::ctor(t_334.p());
                    let a_335 = t_334.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_336.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        446,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_337.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(45).ref_index(), refC(45).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_337.live()
                        }),
                    );
                    AssertHelper::op_assign(t_336.live(), a_335);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__60 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_338, Message);
                    rt::temp!(t_341, basic_string<i8>);
                    rt::temp!(t_340, AssertHelper);
                    Message::ctor(t_338.p());
                    let a_339 = t_338.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_340.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        446,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_341.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(45), refC(45), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_341.live()
                        }),
                    );
                    AssertHelper::op_assign(t_340.live(), a_339);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__61 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_342, Message);
                    rt::temp!(t_345, basic_string<i8>);
                    rt::temp!(t_344, AssertHelper);
                    Message::ctor(t_342.p());
                    let a_343 = t_342.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_344.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        446,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_345.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refC(45), refC(45), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_345.live()
                        }),
                    );
                    AssertHelper::op_assign(t_344.live(), a_343);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__62 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_346, Message);
                    rt::temp!(t_349, basic_string<i8>);
                    rt::temp!(t_348, AssertHelper);
                    Message::ctor(t_346.p());
                    let a_347 = t_346.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_348.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        447,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_349.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refC(45).ref_index(), refC(44).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_349.live()
                        }),
                    );
                    AssertHelper::op_assign(t_348.live(), a_347);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refF(11), refC(44), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_350, Message);
                    rt::temp!(t_352, AssertHelper);
                    Message::ctor(t_350.p());
                    let a_351 = t_350.live() as *const Message;
                    AssertHelper::ctor(
                        t_352.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_352.live(), a_351);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refNullC(44), refNullC(45), module1).type".as_ptr(),
                c"kWasmNullContRef".as_ptr(),
                &Intersection(
                    refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmNullContRef_.p(),
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_353, Message);
                    rt::temp!(t_355, AssertHelper);
                    Message::ctor(t_353.p());
                    let a_354 = t_353.live() as *const Message;
                    AssertHelper::ctor(
                        t_355.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        451,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_355.live(), a_354);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refNullC(44), kWasmContRef, module1).type".as_ptr(),
                c"refNullC(44)".as_ptr(),
                &Intersection(
                    refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmContRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                &refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_356, Message);
                    rt::temp!(t_358, AssertHelper);
                    Message::ctor(t_356.p());
                    let a_357 = t_356.live() as *const Message;
                    AssertHelper::ctor(
                        t_358.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_358.live(), a_357);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refC(44), kWasmContRef, module1).type".as_ptr(),
                c"refC(44)".as_ptr(),
                &Intersection(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmContRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                &refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_359, Message);
                    rt::temp!(t_361, AssertHelper);
                    Message::ctor(t_359.p());
                    let a_360 = t_359.live() as *const Message;
                    AssertHelper::ctor(
                        t_361.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_361.live(), a_360);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refC(44), refC(45), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_362, Message);
                    rt::temp!(t_364, AssertHelper);
                    Message::ctor(t_362.p());
                    let a_363 = t_362.live() as *const Message;
                    AssertHelper::ctor(
                        t_364.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        454,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_364.live(), a_363);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refNullC(44), kWasmNullContRef, module1).type".as_ptr(),
                c"kWasmNullContRef".as_ptr(),
                &Intersection(
                    refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmNullContRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmNullContRef_.p(),
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_365, Message);
                    rt::temp!(t_367, AssertHelper);
                    Message::ctor(t_365.p());
                    let a_366 = t_365.live() as *const Message;
                    AssertHelper::ctor(
                        t_367.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        455,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_367.live(), a_366);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmContRef, kWasmNullContRef, module1).type".as_ptr(),
                c"kWasmNullContRef".as_ptr(),
                &Intersection(kWasmContRef.base.to_ValueType(), kWasmNullContRef.base.to_ValueType(), module1).type_,
                kWasmNullContRef_.p(),
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_368, Message);
                    rt::temp!(t_370, AssertHelper);
                    Message::ctor(t_368.p());
                    let a_369 = t_368.live() as *const Message;
                    AssertHelper::ctor(
                        t_370.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        456,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_370.live(), a_369);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmNullContRef, kWasmContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &Union(kWasmNullContRef.base.to_ValueType(), kWasmContRef.base.to_ValueType(), module1).type_,
                kWasmContRef_.p(),
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_371, Message);
                    rt::temp!(t_373, AssertHelper);
                    Message::ctor(t_371.p());
                    let a_372 = t_371.live() as *const Message;
                    AssertHelper::ctor(
                        t_373.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_373.live(), a_372);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refNullC(44), kWasmContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &Union(
                    refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmContRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmContRef_.p(),
            );
            let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_374, Message);
                    rt::temp!(t_376, AssertHelper);
                    Message::ctor(t_374.p());
                    let a_375 = t_374.live() as *const Message;
                    AssertHelper::ctor(
                        t_376.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        459,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_376.live(), a_375);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refC(44), kWasmContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &Union(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmContRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmContRef_.p(),
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_377, Message);
                    rt::temp!(t_379, AssertHelper);
                    Message::ctor(t_377.p());
                    let a_378 = t_377.live() as *const Message;
                    AssertHelper::ctor(
                        t_379.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        460,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_379.live(), a_378);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refNullC(44), refNullC(45), module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &Union(
                    refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmContRef_.p(),
            );
            let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_380, Message);
                    rt::temp!(t_382, AssertHelper);
                    Message::ctor(t_380.p());
                    let a_381 = t_380.live() as *const Message;
                    AssertHelper::ctor(
                        t_382.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        461,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_382.live(), a_381);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refC(44), refC(45), module1).type".as_ptr(),
                c"kWasmContRef.AsNonNull()".as_ptr(),
                &Union(
                    refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refC(45, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &kWasmContRef.AsNonNull(),
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_383, Message);
                    rt::temp!(t_385, AssertHelper);
                    Message::ctor(t_383.p());
                    let a_384 = t_383.live() as *const Message;
                    AssertHelper::ctor(
                        t_385.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        462,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_385.live(), a_384);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refNullC(44), kWasmNullContRef, module1).type".as_ptr(),
                c"refNullC(44)".as_ptr(),
                &Union(
                    refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmNullContRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                &refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_386, Message);
                    rt::temp!(t_388, AssertHelper);
                    Message::ctor(t_386.p());
                    let a_387 = t_386.live() as *const Message;
                    AssertHelper::ctor(
                        t_388.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        463,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_388.live(), a_387);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmContRef, kWasmNullContRef, module1).type".as_ptr(),
                c"kWasmContRef".as_ptr(),
                &Union(kWasmContRef.base.to_ValueType(), kWasmNullContRef.base.to_ValueType(), module1).type_,
                kWasmContRef_.p(),
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_389, Message);
                    rt::temp!(t_391, AssertHelper);
                    Message::ctor(t_389.p());
                    let a_390 = t_389.live() as *const Message;
                    AssertHelper::ctor(
                        t_391.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        464,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_391.live(), a_390);
                }
            }
        }
        // Canonicalization tests.

        // Groups should only be canonicalized to identical groups.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(22, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__63 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_392, Message);
                    rt::temp!(t_395, basic_string<i8>);
                    rt::temp!(t_394, AssertHelper);
                    Message::ctor(t_392.p());
                    let a_393 = t_392.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_394.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_395.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(22), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_395.live()
                        }),
                    );
                    AssertHelper::op_assign(t_394.live(), a_393);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(22, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: true,
            };
            let _gtest_are__64 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_396, Message);
                    rt::temp!(t_399, basic_string<i8>);
                    rt::temp!(t_398, AssertHelper);
                    Message::ctor(t_396.p());
                    let a_397 = t_396.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_398.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        469,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_399.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(22), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_399.live()
                        }),
                    );
                    AssertHelper::op_assign(t_398.live(), a_397);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullA(19, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(23, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__65 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_400, Message);
                    rt::temp!(t_403, basic_string<i8>);
                    rt::temp!(t_402, AssertHelper);
                    Message::ctor(t_400.p());
                    let a_401 = t_400.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_402.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        470,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_403.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(23), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_403.live()
                        }),
                    );
                    AssertHelper::op_assign(t_402.live(), a_401);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullA(19, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(23, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: true,
            };
            let _gtest_are__66 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_404, Message);
                    rt::temp!(t_407, basic_string<i8>);
                    rt::temp!(t_406, AssertHelper);
                    Message::ctor(t_404.p());
                    let a_405 = t_404.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_406.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        470,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_407.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(23), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_407.live()
                        }),
                    );
                    AssertHelper::op_assign(t_406.live(), a_405);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullF(20, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(24, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__67 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_408, Message);
                    rt::temp!(t_411, basic_string<i8>);
                    rt::temp!(t_410, AssertHelper);
                    Message::ctor(t_408.p());
                    let a_409 = t_408.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_410.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        471,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_411.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(24), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_411.live()
                        }),
                    );
                    AssertHelper::op_assign(t_410.live(), a_409);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullF(20, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(24, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: true,
            };
            let _gtest_are__68 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_412, Message);
                    rt::temp!(t_415, basic_string<i8>);
                    rt::temp!(t_414, AssertHelper);
                    Message::ctor(t_412.p());
                    let a_413 = t_412.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_414.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        471,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_415.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(24), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_415.live()
                        }),
                    );
                    AssertHelper::op_assign(t_414.live(), a_413);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullF(21, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(25, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__69 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_416, Message);
                    rt::temp!(t_419, basic_string<i8>);
                    rt::temp!(t_418, AssertHelper);
                    Message::ctor(t_416.p());
                    let a_417 = t_416.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_418.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_419.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(25), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_419.live()
                        }),
                    );
                    AssertHelper::op_assign(t_418.live(), a_417);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullF(21, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(25, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: true,
            };
            let _gtest_are__70 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_420, Message);
                    rt::temp!(t_423, basic_string<i8>);
                    rt::temp!(t_422, AssertHelper);
                    Message::ctor(t_420.p());
                    let a_421 = t_420.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_422.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        472,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_423.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(25), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_423.live()
                        }),
                    );
                    AssertHelper::op_assign(t_422.live(), a_421);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(26, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__71 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_424, Message);
                    rt::temp!(t_427, basic_string<i8>);
                    rt::temp!(t_426, AssertHelper);
                    Message::ctor(t_424.p());
                    let a_425 = t_424.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_426.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_427.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(26), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_427.live()
                        }),
                    );
                    AssertHelper::op_assign(t_426.live(), a_425);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(26, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__72 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_428, Message);
                    rt::temp!(t_431, basic_string<i8>);
                    rt::temp!(t_430, AssertHelper);
                    Message::ctor(t_428.p());
                    let a_429 = t_428.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_430.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        474,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_431.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(26), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_431.live()
                        }),
                    );
                    AssertHelper::op_assign(t_430.live(), a_429);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullA(19, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(27, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__73 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_432, Message);
                    rt::temp!(t_435, basic_string<i8>);
                    rt::temp!(t_434, AssertHelper);
                    Message::ctor(t_432.p());
                    let a_433 = t_432.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_434.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_435.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(27), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_435.live()
                        }),
                    );
                    AssertHelper::op_assign(t_434.live(), a_433);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullA(19, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(27, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__74 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_436, Message);
                    rt::temp!(t_439, basic_string<i8>);
                    rt::temp!(t_438, AssertHelper);
                    Message::ctor(t_436.p());
                    let a_437 = t_436.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_438.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        475,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_439.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullA(19), refNullA(27), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_439.live()
                        }),
                    );
                    AssertHelper::op_assign(t_438.live(), a_437);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullF(20, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(28, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__75 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_440, Message);
                    rt::temp!(t_443, basic_string<i8>);
                    rt::temp!(t_442, AssertHelper);
                    Message::ctor(t_440.p());
                    let a_441 = t_440.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_442.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_443.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(28), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_443.live()
                        }),
                    );
                    AssertHelper::op_assign(t_442.live(), a_441);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullF(20, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(28, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__76 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_444, Message);
                    rt::temp!(t_447, basic_string<i8>);
                    rt::temp!(t_446, AssertHelper);
                    Message::ctor(t_444.p());
                    let a_445 = t_444.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_446.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        476,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_447.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(20), refNullF(28), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_447.live()
                        }),
                    );
                    AssertHelper::op_assign(t_446.live(), a_445);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullF(21, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(29, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__77 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_448, Message);
                    rt::temp!(t_451, basic_string<i8>);
                    rt::temp!(t_450, AssertHelper);
                    Message::ctor(t_448.p());
                    let a_449 = t_448.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_450.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        477,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_451.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(29), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_451.live()
                        }),
                    );
                    AssertHelper::op_assign(t_450.live(), a_449);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullF(21, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(29, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__78 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_452, Message);
                    rt::temp!(t_455, basic_string<i8>);
                    rt::temp!(t_454, AssertHelper);
                    Message::ctor(t_452.p());
                    let a_453 = t_452.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_454.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        477,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_455.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullF(21), refNullF(29), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_455.live()
                        }),
                    );
                    AssertHelper::op_assign(t_454.live(), a_453);
                }
            }
        }
        // A type should not be canonicalized to an identical one with a different
        // group structure.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__79 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_456, Message);
                    rt::temp!(t_459, basic_string<i8>);
                    rt::temp!(t_458, AssertHelper);
                    Message::ctor(t_456.p());
                    let a_457 = t_456.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_458.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_459.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(17), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_459.live()
                        }),
                    );
                    AssertHelper::op_assign(t_458.live(), a_457);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__80 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_460, Message);
                    rt::temp!(t_463, basic_string<i8>);
                    rt::temp!(t_462, AssertHelper);
                    Message::ctor(t_460.p());
                    let a_461 = t_460.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_462.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_463.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(18), refNullS(17), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_463.live()
                        }),
                    );
                    AssertHelper::op_assign(t_462.live(), a_461);
                }
            }
        }
        // A subtype should also be subtype of an equivalent type.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__81 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_464, Message);
                    rt::temp!(t_467, basic_string<i8>);
                    rt::temp!(t_466, AssertHelper);
                    Message::ctor(t_464.p());
                    let a_465 = t_464.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_466.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_467.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(30).ref_index(), refS(18).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_467.live()
                        }),
                    );
                    AssertHelper::op_assign(t_466.live(), a_465);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__82 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_468, Message);
                    rt::temp!(t_471, basic_string<i8>);
                    rt::temp!(t_470, AssertHelper);
                    Message::ctor(t_468.p());
                    let a_469 = t_468.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_470.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_471.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(18), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_471.live()
                        }),
                    );
                    AssertHelper::op_assign(t_470.live(), a_469);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refS(18, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__83 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_472, Message);
                    rt::temp!(t_475, basic_string<i8>);
                    rt::temp!(t_474, AssertHelper);
                    Message::ctor(t_472.p());
                    let a_473 = t_472.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_474.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        484,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_475.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(18), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_475.live()
                        }),
                    );
                    AssertHelper::op_assign(t_474.live(), a_473);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(22, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__84 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_476, Message);
                    rt::temp!(t_479, basic_string<i8>);
                    rt::temp!(t_478, AssertHelper);
                    Message::ctor(t_476.p());
                    let a_477 = t_476.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_478.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_479.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(30).ref_index(), refS(22).ref_index(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_479.live()
                        }),
                    );
                    AssertHelper::op_assign(t_478.live(), a_477);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(22, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__85 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_480, Message);
                    rt::temp!(t_483, basic_string<i8>);
                    rt::temp!(t_482, AssertHelper);
                    Message::ctor(t_480.p());
                    let a_481 = t_480.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_482.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_483.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(22), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_483.live()
                        }),
                    );
                    AssertHelper::op_assign(t_482.live(), a_481);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refS(22, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__86 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_484, Message);
                    rt::temp!(t_487, basic_string<i8>);
                    rt::temp!(t_486, AssertHelper);
                    Message::ctor(t_484.p());
                    let a_485 = t_484.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_486.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_487.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(22), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_487.live()
                        }),
                    );
                    AssertHelper::op_assign(t_486.live(), a_485);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(26, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__87 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_488, Message);
                    rt::temp!(t_491, basic_string<i8>);
                    rt::temp!(t_490, AssertHelper);
                    Message::ctor(t_488.p());
                    let a_489 = t_488.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_490.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_491.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(26), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_491.live()
                        }),
                    );
                    AssertHelper::op_assign(t_490.live(), a_489);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(30, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        refS(26, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__88 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_492, Message);
                    rt::temp!(t_495, basic_string<i8>);
                    rt::temp!(t_494, AssertHelper);
                    Message::ctor(t_492.p());
                    let a_493 = t_492.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_494.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_495.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(30), refS(26), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_495.live()
                        }),
                    );
                    AssertHelper::op_assign(t_494.live(), a_493);
                }
            }
        }
        // Final types

        // A type is not a valid subtype of a final type.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(33, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(32, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__89 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_496, Message);
                    rt::temp!(t_499, basic_string<i8>);
                    rt::temp!(t_498, AssertHelper);
                    Message::ctor(t_496.p());
                    let a_497 = t_496.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_498.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        491,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_499.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValidSubtypeDefinition(refS(33).ref_index(), refS(32).ref_index(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_499.live()
                        }),
                    );
                    AssertHelper::op_assign(t_498.live(), a_497);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(32, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(34, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__90 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_500, Message);
                    rt::temp!(t_503, basic_string<i8>);
                    rt::temp!(t_502, AssertHelper);
                    Message::ctor(t_500.p());
                    let a_501 = t_500.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_502.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        492,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_503.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(34), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_503.live()
                        }),
                    );
                    AssertHelper::op_assign(t_502.live(), a_501);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(32, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(34, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: true,
            };
            let _gtest_are__91 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_504, Message);
                    rt::temp!(t_507, basic_string<i8>);
                    rt::temp!(t_506, AssertHelper);
                    Message::ctor(t_504.p());
                    let a_505 = t_504.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_506.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        492,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_507.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(34), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_507.live()
                        }),
                    );
                    AssertHelper::op_assign(t_506.live(), a_505);
                }
            }
        }
        // A final and a non-final type are distinct.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(32, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(35, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__92 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_508, Message);
                    rt::temp!(t_511, basic_string<i8>);
                    rt::temp!(t_510, AssertHelper);
                    Message::ctor(t_508.p());
                    let a_509 = t_508.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_510.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_511.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(35), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_511.live()
                        }),
                    );
                    AssertHelper::op_assign(t_510.live(), a_509);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(32, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(35, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__93 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_512, Message);
                    rt::temp!(t_515, basic_string<i8>);
                    rt::temp!(t_514, AssertHelper);
                    Message::ctor(t_512.p());
                    let a_513 = t_512.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_514.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        494,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_515.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(32), refNullS(35), module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_515.live()
                        }),
                    );
                    AssertHelper::op_assign(t_514.live(), a_513);
                }
            }
        }
        // Shared types */
        // A shared type can be a subtype of a shared type.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(39, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)).ref_index(),
                    refS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)).ref_index(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__94 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_516, Message);
                    rt::temp!(t_519, basic_string<i8>);
                    rt::temp!(t_518, AssertHelper);
                    Message::ctor(t_516.p());
                    let a_517 = t_516.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_518.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_519.p(), &raw const gtest_are_.assertion_result, c"ValidSubtypeDefinition(refS(39, SharedFlag{true}).ref_index(), refS(38, SharedFlag{true}).ref_index(), module1)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_519.live()
                        }),
                    );
                    AssertHelper::op_assign(t_518.live(), a_517);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(39, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    refS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__95 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_520, Message);
                    rt::temp!(t_523, basic_string<i8>);
                    rt::temp!(t_522, AssertHelper);
                    Message::ctor(t_520.p());
                    let a_521 = t_520.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_522.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_523.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(39, SharedFlag{true}), refS(38, SharedFlag{true}), module1)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_523.live()
                        }),
                    );
                    AssertHelper::op_assign(t_522.live(), a_521);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(39, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        refS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__96 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_524, Message);
                    rt::temp!(t_527, basic_string<i8>);
                    rt::temp!(t_526, AssertHelper);
                    Message::ctor(t_524.p());
                    let a_525 = t_524.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_526.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        498,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_527.p(), &raw const gtest_are_.assertion_result, c"IsSubtypeOf(refS(39, SharedFlag{true}), refS(38, SharedFlag{true}), module1, module2)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_527.live()
                        }),
                    );
                    AssertHelper::op_assign(t_526.live(), a_525);
                }
            }
        }
        // A shared type is not a valid subtype of a non-shared type and vice versa.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(39, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)).ref_index(),
                    refS(36, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__97 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_528, Message);
                    rt::temp!(t_531, basic_string<i8>);
                    rt::temp!(t_530, AssertHelper);
                    Message::ctor(t_528.p());
                    let a_529 = t_528.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_530.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        500,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_531.p(), &raw const gtest_are_.assertion_result, c"ValidSubtypeDefinition(refS(39, SharedFlag{true}).ref_index(), refS(36).ref_index(), module1)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_531.live()
                        }),
                    );
                    AssertHelper::op_assign(t_530.live(), a_529);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ValidSubtypeDefinition(
                    refS(37, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).ref_index(),
                    refS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)).ref_index(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__98 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_532, Message);
                    rt::temp!(t_535, basic_string<i8>);
                    rt::temp!(t_534, AssertHelper);
                    Message::ctor(t_532.p());
                    let a_533 = t_532.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_534.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        501,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_535.p(), &raw const gtest_are_.assertion_result, c"ValidSubtypeDefinition(refS(37).ref_index(), refS(38, SharedFlag{true}).ref_index(), module1)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_535.live()
                        }),
                    );
                    AssertHelper::op_assign(t_534.live(), a_533);
                }
            }
        }
        // Two shared types are identical. A shared and non-shared type are
        // distinct.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__99 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_536, Message);
                    rt::temp!(t_539, basic_string<i8>);
                    rt::temp!(t_538, AssertHelper);
                    Message::ctor(t_536.p());
                    let a_537 = t_536.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_538.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_539.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(38), refNullS(40), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_539.live()
                        }),
                    );
                    AssertHelper::op_assign(t_538.live(), a_537);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                    module2,
                )),
                expected_result: true,
            };
            let _gtest_are__100 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_540, Message);
                    rt::temp!(t_543, basic_string<i8>);
                    rt::temp!(t_542, AssertHelper);
                    Message::ctor(t_540.p());
                    let a_541 = t_540.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_542.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_543.p(),
                                &raw const gtest_are_.assertion_result,
                                c"EquivalentTypes(refNullS(38), refNullS(40), module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_543.live()
                        }),
                    );
                    AssertHelper::op_assign(t_542.live(), a_541);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes(
                    refNullS(36, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__101 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_544, Message);
                    rt::temp!(t_547, basic_string<i8>);
                    rt::temp!(t_546, AssertHelper);
                    Message::ctor(t_544.p());
                    let a_545 = t_544.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_546.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        505,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_547.p(), &raw const gtest_are_.assertion_result, c"EquivalentTypes(refNullS(36, SharedFlag{false}), refNullS(38, SharedFlag{true}), module1)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_547.live()
                        }),
                    );
                    AssertHelper::op_assign(t_546.live(), a_545);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(EquivalentTypes_WasmModule_ptr(
                    refNullS(36, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(38, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    module1,
                    module2,
                )),
                expected_result: false,
            };
            let _gtest_are__102 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_548, Message);
                    rt::temp!(t_551, basic_string<i8>);
                    rt::temp!(t_550, AssertHelper);
                    Message::ctor(t_548.p());
                    let a_549 = t_548.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_550.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        505,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_551.p(), &raw const gtest_are_.assertion_result, c"EquivalentTypes(refNullS(36, SharedFlag{false}), refNullS(38, SharedFlag{true}), module1, module2)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_551.live()
                        }),
                    );
                    AssertHelper::op_assign(t_550.live(), a_549);
                }
            }
        }
        // Abstract types.
        let Gen: Option<unsafe fn(GenericKind, Nullability, u8) -> ValueType> = Some(ValueType::Generic_plain);
        let kRefAny = kWasmAnyRef.AsNonNull().base.to_ValueType();
        let kRefAnyShared: ValueType = rt::known(Gen)(
            generic_kind::kAny,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefEq = kWasmEqRef.AsNonNull().base.to_ValueType();
        let kRefEqShared: ValueType = rt::known(Gen)(
            generic_kind::kEq,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefI31Shared: ValueType = rt::known(Gen)(
            generic_kind::kI31,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefStructShared: ValueType = rt::known(Gen)(
            generic_kind::kStruct,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefArrayShared: ValueType = rt::known(Gen)(
            generic_kind::kArray,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNoneShared: ValueType = rt::known(Gen)(
            generic_kind::kNone,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefFunc = kWasmFuncRef.AsNonNull().base.to_ValueType();
        let kRefFuncShared: ValueType = rt::known(Gen)(
            generic_kind::kFunc,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNoFuncShared: ValueType = rt::known(Gen)(
            generic_kind::kNoFunc,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNoExternShared: ValueType = rt::known(Gen)(
            generic_kind::kNoExtern,
            kNonNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNullFuncShared: ValueType = rt::known(Gen)(
            generic_kind::kFunc,
            kNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNullEqShared: ValueType = rt::known(Gen)(
            generic_kind::kEq,
            kNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNullExternShared: ValueType = rt::known(Gen)(
            generic_kind::kExtern,
            kNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNullNoneShared: ValueType = rt::known(Gen)(
            generic_kind::kNone,
            kNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNullNoFuncShared: ValueType = rt::known(Gen)(
            generic_kind::kNoFunc,
            kNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        let kRefNullI31Shared: ValueType = rt::known(Gen)(
            generic_kind::kI31,
            kNullable,
            rt::same_bytes(StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefEqShared,
                    kRefAnyShared,
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__103 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_552, Message);
                    rt::temp!(t_555, basic_string<i8>);
                    rt::temp!(t_554, AssertHelper);
                    Message::ctor(t_552.p());
                    let a_553 = t_552.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_554.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        530,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_555.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAnyShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_555.live()
                        }),
                    );
                    AssertHelper::op_assign(t_554.live(), a_553);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefEqShared,
                        kRefAnyShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__104 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_556, Message);
                    rt::temp!(t_559, basic_string<i8>);
                    rt::temp!(t_558, AssertHelper);
                    Message::ctor(t_556.p());
                    let a_557 = t_556.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_558.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        530,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_559.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAnyShared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_559.live()
                        }),
                    );
                    AssertHelper::op_assign(t_558.live(), a_557);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefEqShared,
                    kRefAny,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__105 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_560, Message);
                    rt::temp!(t_563, basic_string<i8>);
                    rt::temp!(t_562, AssertHelper);
                    Message::ctor(t_560.p());
                    let a_561 = t_560.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_562.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        531,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_563.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAny, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_563.live()
                        }),
                    );
                    AssertHelper::op_assign(t_562.live(), a_561);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefEqShared,
                        kRefAny,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__106 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_564, Message);
                    rt::temp!(t_567, basic_string<i8>);
                    rt::temp!(t_566, AssertHelper);
                    Message::ctor(t_564.p());
                    let a_565 = t_564.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_566.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        531,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_567.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEqShared, kRefAny, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_567.live()
                        }),
                    );
                    AssertHelper::op_assign(t_566.live(), a_565);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefEq,
                    kRefAnyShared,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__107 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_568, Message);
                    rt::temp!(t_571, basic_string<i8>);
                    rt::temp!(t_570, AssertHelper);
                    Message::ctor(t_568.p());
                    let a_569 = t_568.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_570.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_571.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEq, kRefAnyShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_571.live()
                        }),
                    );
                    AssertHelper::op_assign(t_570.live(), a_569);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefEq,
                        kRefAnyShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__108 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_572, Message);
                    rt::temp!(t_575, basic_string<i8>);
                    rt::temp!(t_574, AssertHelper);
                    Message::ctor(t_572.p());
                    let a_573 = t_572.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_574.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        532,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_575.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefEq, kRefAnyShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_575.live()
                        }),
                    );
                    AssertHelper::op_assign(t_574.live(), a_573);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefFuncShared,
                    kRefAnyShared,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__109 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_576, Message);
                    rt::temp!(t_579, basic_string<i8>);
                    rt::temp!(t_578, AssertHelper);
                    Message::ctor(t_576.p());
                    let a_577 = t_576.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_578.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_579.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefFuncShared, kRefAnyShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_579.live()
                        }),
                    );
                    AssertHelper::op_assign(t_578.live(), a_577);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefFuncShared,
                        kRefAnyShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__110 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_580, Message);
                    rt::temp!(t_583, basic_string<i8>);
                    rt::temp!(t_582, AssertHelper);
                    Message::ctor(t_580.p());
                    let a_581 = t_580.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_582.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        533,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_583.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefFuncShared, kRefAnyShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_583.live()
                        }),
                    );
                    AssertHelper::op_assign(t_582.live(), a_581);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefNullNoneShared,
                    kRefNullI31Shared,
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__111 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_584, Message);
                    rt::temp!(t_587, basic_string<i8>);
                    rt::temp!(t_586, AssertHelper);
                    Message::ctor(t_584.p());
                    let a_585 = t_584.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_586.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        534,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_587.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, kRefNullI31Shared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_587.live()
                        }),
                    );
                    AssertHelper::op_assign(t_586.live(), a_585);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefNullNoneShared,
                        kRefNullI31Shared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__112 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_588, Message);
                    rt::temp!(t_591, basic_string<i8>);
                    rt::temp!(t_590, AssertHelper);
                    Message::ctor(t_588.p());
                    let a_589 = t_588.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_590.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        534,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_591.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, kRefNullI31Shared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_591.live()
                        }),
                    );
                    AssertHelper::op_assign(t_590.live(), a_589);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefNullNoFuncShared,
                    kRefNullFuncShared,
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__113 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_592, Message);
                    rt::temp!(t_595, basic_string<i8>);
                    rt::temp!(t_594, AssertHelper);
                    Message::ctor(t_592.p());
                    let a_593 = t_592.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_594.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        535,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_595.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, kRefNullFuncShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_595.live()
                        }),
                    );
                    AssertHelper::op_assign(t_594.live(), a_593);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefNullNoFuncShared,
                        kRefNullFuncShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__114 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_596, Message);
                    rt::temp!(t_599, basic_string<i8>);
                    rt::temp!(t_598, AssertHelper);
                    Message::ctor(t_596.p());
                    let a_597 = t_596.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_598.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        535,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_599.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, kRefNullFuncShared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_599.live()
                        }),
                    );
                    AssertHelper::op_assign(t_598.live(), a_597);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    kRefNullEqShared,
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__115 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_600, Message);
                    rt::temp!(t_603, basic_string<i8>);
                    rt::temp!(t_602, AssertHelper);
                    Message::ctor(t_600.p());
                    let a_601 = t_600.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_602.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        536,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_603.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullEqShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_603.live()
                        }),
                    );
                    AssertHelper::op_assign(t_602.live(), a_601);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        kRefNullEqShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__116 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_604, Message);
                    rt::temp!(t_607, basic_string<i8>);
                    rt::temp!(t_606, AssertHelper);
                    Message::ctor(t_604.p());
                    let a_605 = t_604.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_606.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        536,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_607.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullEqShared, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_607.live()
                        }),
                    );
                    AssertHelper::op_assign(t_606.live(), a_605);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefNullNoneShared,
                    refNullS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__117 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_608, Message);
                    rt::temp!(t_611, basic_string<i8>);
                    rt::temp!(t_610, AssertHelper);
                    Message::ctor(t_608.p());
                    let a_609 = t_608.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_610.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        537,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_611.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, refNullS(40, SharedFlag{true}), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_611.live()
                        }),
                    );
                    AssertHelper::op_assign(t_610.live(), a_609);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefNullNoneShared,
                        refNullS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__118 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_612, Message);
                    rt::temp!(t_615, basic_string<i8>);
                    rt::temp!(t_614, AssertHelper);
                    Message::ctor(t_612.p());
                    let a_613 = t_612.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_614.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        537,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_615.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoneShared, refNullS(40, SharedFlag{true}), module1, module2)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_615.live()
                        }),
                    );
                    AssertHelper::op_assign(t_614.live(), a_613);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    kWasmEqRef.base.to_ValueType(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__119 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_616, Message);
                    rt::temp!(t_619, basic_string<i8>);
                    rt::temp!(t_618, AssertHelper);
                    Message::ctor(t_616.p());
                    let a_617 = t_616.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_618.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        538,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_619.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kWasmEqRef, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_619.live()
                        }),
                    );
                    AssertHelper::op_assign(t_618.live(), a_617);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        kWasmEqRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__120 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_620, Message);
                    rt::temp!(t_623, basic_string<i8>);
                    rt::temp!(t_622, AssertHelper);
                    Message::ctor(t_620.p());
                    let a_621 = t_620.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_622.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        538,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_623.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kWasmEqRef, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_623.live()
                        }),
                    );
                    AssertHelper::op_assign(t_622.live(), a_621);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    kRefNullExternShared,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__121 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_624, Message);
                    rt::temp!(t_627, basic_string<i8>);
                    rt::temp!(t_626, AssertHelper);
                    Message::ctor(t_624.p());
                    let a_625 = t_624.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_626.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_627.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullExternShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_627.live()
                        }),
                    );
                    AssertHelper::op_assign(t_626.live(), a_625);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        kRefNullExternShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__122 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_628, Message);
                    rt::temp!(t_631, basic_string<i8>);
                    rt::temp!(t_630, AssertHelper);
                    Message::ctor(t_628.p());
                    let a_629 = t_628.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_630.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        539,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_631.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(40, SharedFlag{true}), kRefNullExternShared, module1, module2)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_631.live()
                        }),
                    );
                    AssertHelper::op_assign(t_630.live(), a_629);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    kRefNullFuncShared,
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__123 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_632, Message);
                    rt::temp!(t_635, basic_string<i8>);
                    rt::temp!(t_634, AssertHelper);
                    Message::ctor(t_632.p());
                    let a_633 = t_632.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_634.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        540,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_635.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kRefNullFuncShared, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_635.live()
                        }),
                    );
                    AssertHelper::op_assign(t_634.live(), a_633);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        kRefNullFuncShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__124 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_636, Message);
                    rt::temp!(t_639, basic_string<i8>);
                    rt::temp!(t_638, AssertHelper);
                    Message::ctor(t_636.p());
                    let a_637 = t_636.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_638.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        540,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_639.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kRefNullFuncShared, module1, module2)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_639.live()
                        }),
                    );
                    AssertHelper::op_assign(t_638.live(), a_637);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefNullNoFuncShared,
                    refNullF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__125 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_640, Message);
                    rt::temp!(t_643, basic_string<i8>);
                    rt::temp!(t_642, AssertHelper);
                    Message::ctor(t_640.p());
                    let a_641 = t_640.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_642.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        541,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_643.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refNullF(41, SharedFlag{true}), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_643.live()
                        }),
                    );
                    AssertHelper::op_assign(t_642.live(), a_641);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefNullNoFuncShared,
                        refNullF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__126 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_644, Message);
                    rt::temp!(t_647, basic_string<i8>);
                    rt::temp!(t_646, AssertHelper);
                    Message::ctor(t_644.p());
                    let a_645 = t_644.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_646.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        541,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_647.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refNullF(41, SharedFlag{true}), module1, module2)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_647.live()
                        }),
                    );
                    AssertHelper::op_assign(t_646.live(), a_645);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kRefNullNoFuncShared,
                    refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__127 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_648, Message);
                    rt::temp!(t_651, basic_string<i8>);
                    rt::temp!(t_650, AssertHelper);
                    Message::ctor(t_648.p());
                    let a_649 = t_648.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_650.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        542,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_651.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refF(41, SharedFlag{true}), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_651.live()
                        }),
                    );
                    AssertHelper::op_assign(t_650.live(), a_649);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kRefNullNoFuncShared,
                        refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__128 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_652, Message);
                    rt::temp!(t_655, basic_string<i8>);
                    rt::temp!(t_654, AssertHelper);
                    Message::ctor(t_652.p());
                    let a_653 = t_652.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_654.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        542,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_655.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kRefNullNoFuncShared, refF(41, SharedFlag{true}), module1, module2)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_655.live()
                        }),
                    );
                    AssertHelper::op_assign(t_654.live(), a_653);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    kWasmSharedAnyRef.base.to_ValueType(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__129 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_656, Message);
                    rt::temp!(t_659, basic_string<i8>);
                    rt::temp!(t_658, AssertHelper);
                    Message::ctor(t_656.p());
                    let a_657 = t_656.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_658.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        543,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_659.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmSharedAnyRef, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_659.live()
                        }),
                    );
                    AssertHelper::op_assign(t_658.live(), a_657);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        kWasmSharedAnyRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__130 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_660, Message);
                    rt::temp!(t_663, basic_string<i8>);
                    rt::temp!(t_662, AssertHelper);
                    Message::ctor(t_660.p());
                    let a_661 = t_660.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_662.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        543,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_663.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmSharedAnyRef, module1, module2)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_663.live()
                        }),
                    );
                    AssertHelper::op_assign(t_662.live(), a_661);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                    kWasmFuncRef.base.to_ValueType(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__131 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_664, Message);
                    rt::temp!(t_667, basic_string<i8>);
                    rt::temp!(t_666, AssertHelper);
                    Message::ctor(t_664.p());
                    let a_665 = t_664.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_666.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        544,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_667.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmFuncRef, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_667.live()
                        }),
                    );
                    AssertHelper::op_assign(t_666.live(), a_665);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true)),
                        kWasmFuncRef.base.to_ValueType(),
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__132 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_668, Message);
                    rt::temp!(t_671, basic_string<i8>);
                    rt::temp!(t_670, AssertHelper);
                    Message::ctor(t_668.p());
                    let a_669 = t_668.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_670.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        544,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_671.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(41, SharedFlag{true}), kWasmFuncRef, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_671.live()
                        }),
                    );
                    AssertHelper::op_assign(t_670.live(), a_669);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kRefStructShared,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__133 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_672, Message);
                    rt::temp!(t_675, basic_string<i8>);
                    rt::temp!(t_674, AssertHelper);
                    Message::ctor(t_672.p());
                    let a_673 = t_672.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_674.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        545,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_675.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), kRefStructShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_675.live()
                        }),
                    );
                    AssertHelper::op_assign(t_674.live(), a_673);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        kRefStructShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__134 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_676, Message);
                    rt::temp!(t_679, basic_string<i8>);
                    rt::temp!(t_678, AssertHelper);
                    Message::ctor(t_676.p());
                    let a_677 = t_676.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_678.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        545,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_679.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refS(0), kRefStructShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_679.live()
                        }),
                    );
                    AssertHelper::op_assign(t_678.live(), a_677);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kRefArrayShared,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__135 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_680, Message);
                    rt::temp!(t_683, basic_string<i8>);
                    rt::temp!(t_682, AssertHelper);
                    Message::ctor(t_680.p());
                    let a_681 = t_680.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_682.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_683.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), kRefArrayShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_683.live()
                        }),
                    );
                    AssertHelper::op_assign(t_682.live(), a_681);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        kRefArrayShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__136 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_684, Message);
                    rt::temp!(t_687, basic_string<i8>);
                    rt::temp!(t_686, AssertHelper);
                    Message::ctor(t_684.p());
                    let a_685 = t_684.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_686.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_687.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refA(2), kRefArrayShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_687.live()
                        }),
                    );
                    AssertHelper::op_assign(t_686.live(), a_685);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kRefFuncShared,
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__137 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_688, Message);
                    rt::temp!(t_691, basic_string<i8>);
                    rt::temp!(t_690, AssertHelper);
                    Message::ctor(t_688.p());
                    let a_689 = t_688.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_690.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_691.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), kRefFuncShared, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_691.live()
                        }),
                    );
                    AssertHelper::op_assign(t_690.live(), a_689);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                        kRefFuncShared,
                        module1,
                        module2,
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__138 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_692, Message);
                    rt::temp!(t_695, basic_string<i8>);
                    rt::temp!(t_694, AssertHelper);
                    Message::ctor(t_692.p());
                    let a_693 = t_692.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_694.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        547,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_695.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(refF(10), kRefFuncShared, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_695.live()
                        }),
                    );
                    AssertHelper::op_assign(t_694.live(), a_693);
                }
            }
        }
        // Unions and intersections.

        // Distinct numeric types are unrelated.
        for type1 in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()) {
            for type2 in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_ValueType(
                        &raw mut gtest_ar,
                        c"Union(type1, type2, module1).type".as_ptr(),
                        c"(type1 == type2 ? type1 : kWasmTop)".as_ptr(),
                        &Union(type1, type2, module1).type_,
                        &if type1.op_eq(type2) { type1 } else { kWasmTop.base.to_ValueType() },
                    );
                    let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_696, Message);
                            rt::temp!(t_698, AssertHelper);
                            Message::ctor(t_696.p());
                            let a_697 = t_696.live() as *const Message;
                            AssertHelper::ctor(
                                t_698.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                554,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_698.live(), a_697);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_ValueType(
                        &raw mut gtest_ar,
                        c"Intersection(type1, type2, module1).type".as_ptr(),
                        c"(type1 == type2 ? type1 : kWasmBottom)".as_ptr(),
                        &Intersection(type1, type2, module1).type_,
                        &if type1.op_eq(type2) { type1 } else { kWasmBottom.base.to_ValueType() },
                    );
                    let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_699, Message);
                            rt::temp!(t_701, AssertHelper);
                            Message::ctor(t_699.p());
                            let a_700 = t_699.live() as *const Message;
                            AssertHelper::ctor(
                                t_701.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                555,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_701.live(), a_700);
                        }
                    }
                }
            }
        }
        // Numeric and reference types are unrelated.
        for type1 in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()) {
            for type2 in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Union(type1, type2, module1).type".as_ptr(),
                        c"kWasmTop".as_ptr(),
                        &Union(type1, type2, module1).type_,
                        kWasmTop_.p(),
                    );
                    let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_702, Message);
                            rt::temp!(t_704, AssertHelper);
                            Message::ctor(t_702.p());
                            let a_703 = t_702.live() as *const Message;
                            AssertHelper::ctor(
                                t_704.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                561,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_704.live(), a_703);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Intersection(type1, type2, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &Intersection(type1, type2, module1).type_,
                        kWasmBottom_.p(),
                    );
                    let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_705, Message);
                            rt::temp!(t_707, AssertHelper);
                            Message::ctor(t_705.p());
                            let a_706 = t_705.live() as *const Message;
                            AssertHelper::ctor(
                                t_707.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                562,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_707.live(), a_706);
                        }
                    }
                }
            }
        }
        // Reference type vs. itself and anyref.
        for type_ in rt::values_in(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()) {
            rt::local!(gtest_trace_568, ScopedTrace);
            {
                rt::temp!(t_708, basic_string<i8>);
                ScopedTrace::ctor_string_ref(
                    gtest_trace_568,
                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                    568,
                    {
                        ValueTypeBase::name(t_708.p(), &raw const type_.base);
                        t_708.live()
                    },
                );
            }
            let _gtest_trace_568 = rt::guard(gtest_trace_568);
            let inexact_type = type_.AsExact(kAnySubtype);
            if kWasmStringViewIter.base.op_eq(type_)
                || kWasmStringViewWtf8.base.op_eq(type_)
                || kWasmStringViewWtf16.base.op_eq(type_)
            {
                // String views aren't subtypes of any nor supertypes of null.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Intersection(type, kWasmAnyRef, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &Intersection(type_, kWasmAnyRef.base.to_ValueType(), module1).type_,
                        kWasmBottom_.p(),
                    );
                    let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_709, Message);
                            rt::temp!(t_711, AssertHelper);
                            Message::ctor(t_709.p());
                            let a_710 = t_709.live() as *const Message;
                            AssertHelper::ctor(
                                t_711.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                573,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_711.live(), a_710);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Intersection(type, kWasmNullRef, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &Intersection(type_, kWasmNullRef.base.to_ValueType(), module1).type_,
                        kWasmBottom_.p(),
                    );
                    let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_712, Message);
                            rt::temp!(t_714, AssertHelper);
                            Message::ctor(t_712.p());
                            let a_713 = t_712.live() as *const Message;
                            AssertHelper::ctor(
                                t_714.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                574,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_714.live(), a_713);
                        }
                    }
                }
            } else if kWasmFuncRef.base.op_eq(type_)
                || kWasmNullFuncRef.base.op_eq(type_)
                || inexact_type.op_eq(refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || inexact_type.op_eq(refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || kWasmExternRef.base.op_eq(type_)
                || kWasmNullExternRef.base.op_eq(type_)
                || kWasmRefNullExternString.base.op_eq(type_)
                || kWasmContRef.base.op_eq(type_)
                || kWasmNullContRef.base.op_eq(type_)
                || kWasmExnRef.base.op_eq(type_)
                || kWasmNullExnRef.base.op_eq(type_)
                || kWasmWaitqueueRef.base.op_eq(type_)
                || kWasmNullWaitqueueRef.base.op_eq(type_)
                || inexact_type.op_eq(refNullC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
                || inexact_type.op_eq(refC(44, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)))
            {
                // func, cont and extern types don't share the same type hierarchy as
                // anyref.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Union(type, kWasmAnyRef, module1).type".as_ptr(),
                        c"kWasmTop".as_ptr(),
                        &Union(type_, kWasmAnyRef.base.to_ValueType(), module1).type_,
                        kWasmTop_.p(),
                    );
                    let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_715, Message);
                            rt::temp!(t_717, AssertHelper);
                            Message::ctor(t_715.p());
                            let a_716 = t_715.live() as *const Message;
                            AssertHelper::ctor(
                                t_717.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                586,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_717.live(), a_716);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Intersection(type, kWasmAnyRef, module1).type".as_ptr(),
                        c"kWasmBottom".as_ptr(),
                        &Intersection(type_, kWasmAnyRef.base.to_ValueType(), module1).type_,
                        kWasmBottom_.p(),
                    );
                    let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_718, Message);
                            rt::temp!(t_720, AssertHelper);
                            Message::ctor(t_718.p());
                            let a_719 = t_718.live() as *const Message;
                            AssertHelper::ctor(
                                t_720.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                587,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_720.live(), a_719);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Union(kWasmAnyRef, type, module1).type".as_ptr(),
                        c"kWasmAnyRef".as_ptr(),
                        &Union(kWasmAnyRef.base.to_ValueType(), type_, module1).type_,
                        kWasmAnyRef_.p(),
                    );
                    let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_721, Message);
                            rt::temp!(t_723, AssertHelper);
                            Message::ctor(t_721.p());
                            let a_722 = t_721.live() as *const Message;
                            AssertHelper::ctor(
                                t_723.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                589,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_723.live(), a_722);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_ValueType(
                        &raw mut gtest_ar,
                        c"Intersection(kWasmAnyRef, type, module1).type".as_ptr(),
                        c"type".as_ptr(),
                        &Intersection(kWasmAnyRef.base.to_ValueType(), type_, module1).type_,
                        &raw const type_,
                    );
                    let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_724, Message);
                            rt::temp!(t_726, AssertHelper);
                            Message::ctor(t_724.p());
                            let a_725 = t_724.live() as *const Message;
                            AssertHelper::ctor(
                                t_726.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                590,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_726.live(), a_725);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_IndependentHeapType(
                        &raw mut gtest_ar,
                        c"Union(kWasmAnyRef.AsNonNull(), type, module1).type".as_ptr(),
                        c"type.is_nullable() ? kWasmAnyRef : kWasmAnyRef.AsNonNull()".as_ptr(),
                        &Union(kWasmAnyRef.AsNonNull().base.to_ValueType(), type_, module1).type_,
                        &if type_.base.is_nullable() { kWasmAnyRef } else { kWasmAnyRef.AsNonNull() },
                    );
                    let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_727, Message);
                            rt::temp!(t_729, AssertHelper);
                            Message::ctor(t_727.p());
                            let a_728 = t_727.live() as *const Message;
                            AssertHelper::ctor(
                                t_729.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                592,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_729.live(), a_728);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_ValueType(
                        &raw mut gtest_ar,
                        c"Intersection(kWasmAnyRef.AsNonNull(), type, module1).type".as_ptr(),
                        c"type != kWasmNullRef ? type.AsNonNull() : kWasmBottom".as_ptr(),
                        &Intersection(kWasmAnyRef.AsNonNull().base.to_ValueType(), type_, module1).type_,
                        &if !kWasmNullRef.base.op_eq(type_) {
                            type_.AsNonNull()
                        } else {
                            kWasmBottom.base.to_ValueType()
                        },
                    );
                    let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_730, Message);
                            rt::temp!(t_732, AssertHelper);
                            Message::ctor(t_730.p());
                            let a_731 = t_730.live() as *const Message;
                            AssertHelper::ctor(
                                t_732.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                594,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_732.live(), a_731);
                        }
                    }
                }
            }
        }
        // Exact and inexact versions of the same type
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refF(11), refF(11).AsExact(), module1).type".as_ptr(),
                c"refF(11)".as_ptr(),
                &Union(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_733, Message);
                    rt::temp!(t_735, AssertHelper);
                    Message::ctor(t_733.p());
                    let a_734 = t_733.live() as *const Message;
                    AssertHelper::ctor(
                        t_735.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        599,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_735.live(), a_734);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refF(11), refF(11).AsExact(), module1).type".as_ptr(),
                c"refF(11).AsExact()".as_ptr(),
                &Intersection(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
            );
            let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_736, Message);
                    rt::temp!(t_738, AssertHelper);
                    Message::ctor(t_736.p());
                    let a_737 = t_736.live() as *const Message;
                    AssertHelper::ctor(
                        t_738.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        600,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_738.live(), a_737);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refNullS(0), refNullS(0).AsExact(), module1).type".as_ptr(),
                c"refNullS(0)".as_ptr(),
                &Union(
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_61 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_739, Message);
                    rt::temp!(t_741, AssertHelper);
                    Message::ctor(t_739.p());
                    let a_740 = t_739.live() as *const Message;
                    AssertHelper::ctor(
                        t_741.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_741.live(), a_740);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refNullS(0), refNullS(0).AsExact(), module1).type".as_ptr(),
                c"refNullS(0).AsExact()".as_ptr(),
                &Intersection(
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
            );
            let _gtest_ar_62 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_742, Message);
                    rt::temp!(t_744, AssertHelper);
                    Message::ctor(t_742.p());
                    let a_743 = t_742.live() as *const Message;
                    AssertHelper::ctor(
                        t_744.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        602,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_744.live(), a_743);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, refF(11).AsExact(), module1).type".as_ptr(),
                c"refNullF(11).AsExact()".as_ptr(),
                &Union(
                    kWasmNullFuncRef.base.to_ValueType(),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
            );
            let _gtest_ar_63 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_745, Message);
                    rt::temp!(t_747, AssertHelper);
                    Message::ctor(t_745.p());
                    let a_746 = t_745.live() as *const Message;
                    AssertHelper::ctor(
                        t_747.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_747.live(), a_746);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, refF(11).AsExact(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    kWasmNullFuncRef.base.to_ValueType(),
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_64 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_748, Message);
                    rt::temp!(t_750, AssertHelper);
                    Message::ctor(t_748.p());
                    let a_749 = t_748.live() as *const Message;
                    AssertHelper::ctor(
                        t_750.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        604,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_750.live(), a_749);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refF(11).AsExact(), refNullF(11).AsExact(), module1).type".as_ptr(),
                c"refNullF(11).AsExact()".as_ptr(),
                &Union(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
            );
            let _gtest_ar_65 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_751, Message);
                    rt::temp!(t_753, AssertHelper);
                    Message::ctor(t_751.p());
                    let a_752 = t_751.live() as *const Message;
                    AssertHelper::ctor(
                        t_753.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_753.live(), a_752);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refF(11).AsExact(), refNullF(11).AsExact(), module1).type".as_ptr(),
                c"refF(11).AsExact()".as_ptr(),
                &Intersection(
                    refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
            );
            let _gtest_ar_66 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_754, Message);
                    rt::temp!(t_756, AssertHelper);
                    Message::ctor(t_754.p());
                    let a_755 = t_754.live() as *const Message;
                    AssertHelper::ctor(
                        t_756.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        606,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_756.live(), a_755);
                }
            }
        }
        // Abstract types vs abstract types.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &Union(kWasmEqRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmEqRef_.p(),
            );
            let _gtest_ar_67 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_757, Message);
                    rt::temp!(t_759, AssertHelper);
                    Message::ctor(t_757.p());
                    let a_758 = t_757.live() as *const Message;
                    AssertHelper::ctor(
                        t_759.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        609,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_759.live(), a_758);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &Union(kWasmEqRef.base.to_ValueType(), kWasmI31Ref.base.to_ValueType(), module1).type_,
                kWasmEqRef_.p(),
            );
            let _gtest_ar_68 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_760, Message);
                    rt::temp!(t_762, AssertHelper);
                    Message::ctor(t_760.p());
                    let a_761 = t_760.live() as *const Message;
                    AssertHelper::ctor(
                        t_762.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_762.live(), a_761);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &Union(kWasmEqRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmEqRef_.p(),
            );
            let _gtest_ar_69 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_763, Message);
                    rt::temp!(t_765, AssertHelper);
                    Message::ctor(t_763.p());
                    let a_764 = t_763.live() as *const Message;
                    AssertHelper::ctor(
                        t_765.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        611,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_765.live(), a_764);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &Union(kWasmEqRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmEqRef_.p(),
            );
            let _gtest_ar_70 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_766, Message);
                    rt::temp!(t_768, AssertHelper);
                    Message::ctor(t_766.p());
                    let a_767 = t_766.live() as *const Message;
                    AssertHelper::ctor(
                        t_768.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        612,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_768.live(), a_767);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmStructRef.AsCanBeI31()".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), kWasmI31Ref.base.to_ValueType(), module1).type_,
                &kWasmStructRef.AsCanBeI31(true),
            );
            let _gtest_ar_71 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_769, Message);
                    rt::temp!(t_771, AssertHelper);
                    Message::ctor(t_769.p());
                    let a_770 = t_769.live() as *const Message;
                    AssertHelper::ctor(
                        t_771.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        613,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_771.live(), a_770);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonI31()".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                &kWasmEqRef.AsNonI31(),
            );
            let _gtest_ar_72 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_772, Message);
                    rt::temp!(t_774, AssertHelper);
                    Message::ctor(t_772.p());
                    let a_773 = t_772.live() as *const Message;
                    AssertHelper::ctor(
                        t_774.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_774.live(), a_773);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmStructRef_.p(),
            );
            let _gtest_ar_73 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_775, Message);
                    rt::temp!(t_777, AssertHelper);
                    Message::ctor(t_775.p());
                    let a_776 = t_775.live() as *const Message;
                    AssertHelper::ctor(
                        t_777.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        615,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_777.live(), a_776);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref.AsNonNull(), kWasmArrayRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmArrayRef.AsNonNull().AsCanBeI31()".as_ptr(),
                &Union(
                    kWasmI31Ref.AsNonNull().base.to_ValueType(),
                    kWasmArrayRef.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                &kWasmArrayRef.AsNonNull().AsCanBeI31(true),
            );
            let _gtest_ar_74 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_778, Message);
                    rt::temp!(t_780, AssertHelper);
                    Message::ctor(t_778.p());
                    let a_779 = t_778.live() as *const Message;
                    AssertHelper::ctor(
                        t_780.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        617,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_780.live(), a_779);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmI31Ref".as_ptr(),
                &Union(kWasmI31Ref.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmI31Ref_.p(),
            );
            let _gtest_ar_75 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_781, Message);
                    rt::temp!(t_783, AssertHelper);
                    Message::ctor(t_781.p());
                    let a_782 = t_781.live() as *const Message;
                    AssertHelper::ctor(
                        t_783.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        618,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_783.live(), a_782);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &Union(kWasmArrayRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmArrayRef_.p(),
            );
            let _gtest_ar_76 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_784, Message);
                    rt::temp!(t_786, AssertHelper);
                    Message::ctor(t_784.p());
                    let a_785 = t_784.live() as *const Message;
                    AssertHelper::ctor(
                        t_786.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        619,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_786.live(), a_785);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef.AsNonNull(), kWasmI31Ref.AsNonNull(), module1).type".as_ptr(),
                c"kWasmStructRef.AsNonNull().AsCanBeI31()".as_ptr(),
                &Union(
                    kWasmStructRef.AsNonNull().base.to_ValueType(),
                    kWasmI31Ref.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                &kWasmStructRef.AsNonNull().AsCanBeI31(true),
            );
            let _gtest_ar_77 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_787, Message);
                    rt::temp!(t_789, AssertHelper);
                    Message::ctor(t_787.p());
                    let a_788 = t_787.live() as *const Message;
                    AssertHelper::ctor(
                        t_789.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_789.live(), a_788);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref.AsNonNull(), kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmArrayRef.AsCanBeI31()".as_ptr(),
                &Union(kWasmI31Ref.AsNonNull().base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                &kWasmArrayRef.AsCanBeI31(true),
            );
            let _gtest_ar_78 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_790, Message);
                    rt::temp!(t_792, AssertHelper);
                    Message::ctor(t_790.p());
                    let a_791 = t_790.live() as *const Message;
                    AssertHelper::ctor(
                        t_792.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        622,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_792.live(), a_791);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmAnyRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmAnyRef".as_ptr(),
                &Union(kWasmAnyRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmAnyRef_.p(),
            );
            let _gtest_ar_79 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_793, Message);
                    rt::temp!(t_795, AssertHelper);
                    Message::ctor(t_793.p());
                    let a_794 = t_793.live() as *const Message;
                    AssertHelper::ctor(
                        t_795.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        623,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_795.live(), a_794);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmExternRef, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmExternRef".as_ptr(),
                &Union(kWasmExternRef.base.to_ValueType(), kWasmNullExternRef.base.to_ValueType(), module1).type_,
                kWasmExternRef_.p(),
            );
            let _gtest_ar_80 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_796, Message);
                    rt::temp!(t_798, AssertHelper);
                    Message::ctor(t_796.p());
                    let a_797 = t_796.live() as *const Message;
                    AssertHelper::ctor(
                        t_798.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_798.live(), a_797);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmRefNullExternString".as_ptr(),
                &Union(kWasmRefNullExternString.base.to_ValueType(), kWasmNullExternRef.base.to_ValueType(), module1)
                    .type_,
                kWasmRefNullExternString_.p(),
            );
            let _gtest_ar_81 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_799, Message);
                    rt::temp!(t_801, AssertHelper);
                    Message::ctor(t_799.p());
                    let a_800 = t_799.live() as *const Message;
                    AssertHelper::ctor(
                        t_801.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        625,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_801.live(), a_800);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString.AsNonNull(), kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmRefNullExternString".as_ptr(),
                &Union(
                    kWasmRefNullExternString.AsNonNull().base.to_ValueType(),
                    kWasmNullExternRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmRefNullExternString_.p(),
            );
            let _gtest_ar_82 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_802, Message);
                    rt::temp!(t_804, AssertHelper);
                    Message::ctor(t_802.p());
                    let a_803 = t_802.live() as *const Message;
                    AssertHelper::ctor(
                        t_804.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_804.live(), a_803);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmExternRef, module1).type".as_ptr(),
                c"kWasmExternRef".as_ptr(),
                &Union(kWasmRefNullExternString.base.to_ValueType(), kWasmExternRef.base.to_ValueType(), module1).type_,
                kWasmExternRef_.p(),
            );
            let _gtest_ar_83 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_805, Message);
                    rt::temp!(t_807, AssertHelper);
                    Message::ctor(t_805.p());
                    let a_806 = t_805.live() as *const Message;
                    AssertHelper::ctor(
                        t_807.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_807.live(), a_806);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmRefNullExternString.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_84 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_808, Message);
                    rt::temp!(t_810, AssertHelper);
                    Message::ctor(t_808.p());
                    let a_809 = t_808.live() as *const Message;
                    AssertHelper::ctor(
                        t_810.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_810.live(), a_809);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmRefNullExternString.base.to_ValueType(), kWasmFuncRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_85 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_811, Message);
                    rt::temp!(t_813, AssertHelper);
                    Message::ctor(t_811.p());
                    let a_812 = t_811.live() as *const Message;
                    AssertHelper::ctor(
                        t_813.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        630,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_813.live(), a_812);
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
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmRefNullExternString.base.to_ValueType(), kWasmStringRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_86 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_814, Message);
                    rt::temp!(t_816, AssertHelper);
                    Message::ctor(t_814.p());
                    let a_815 = t_814.live() as *const Message;
                    AssertHelper::ctor(
                        t_816.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        636,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_816.live(), a_815);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmRefNullExternString.AsNonNull(), kWasmStringRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(
                    kWasmRefNullExternString.AsNonNull().base.to_ValueType(),
                    kWasmStringRef.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_87 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_817, Message);
                    rt::temp!(t_819, AssertHelper);
                    Message::ctor(t_817.p());
                    let a_818 = t_817.live() as *const Message;
                    AssertHelper::ctor(
                        t_819.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        638,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_819.live(), a_818);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmNullFuncRef, module1).type".as_ptr(),
                c"kWasmFuncRef".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), kWasmNullFuncRef.base.to_ValueType(), module1).type_,
                kWasmFuncRef_.p(),
            );
            let _gtest_ar_88 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_820, Message);
                    rt::temp!(t_822, AssertHelper);
                    Message::ctor(t_820.p());
                    let a_821 = t_820.live() as *const Message;
                    AssertHelper::ctor(
                        t_822.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        639,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_822.live(), a_821);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_89 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_823, Message);
                    rt::temp!(t_825, AssertHelper);
                    Message::ctor(t_823.p());
                    let a_824 = t_823.live() as *const Message;
                    AssertHelper::ctor(
                        t_825.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_825.live(), a_824);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_90 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_826, Message);
                    rt::temp!(t_828, AssertHelper);
                    Message::ctor(t_826.p());
                    let a_827 = t_826.live() as *const Message;
                    AssertHelper::ctor(
                        t_828.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        641,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_828.live(), a_827);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_91 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_829, Message);
                    rt::temp!(t_831, AssertHelper);
                    Message::ctor(t_829.p());
                    let a_830 = t_829.live() as *const Message;
                    AssertHelper::ctor(
                        t_831.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_831.live(), a_830);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_92 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_832, Message);
                    rt::temp!(t_834, AssertHelper);
                    Message::ctor(t_832.p());
                    let a_833 = t_832.live() as *const Message;
                    AssertHelper::ctor(
                        t_834.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        643,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_834.live(), a_833);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmAnyRef".as_ptr(),
                &Union(kWasmStringRef.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1).type_,
                kWasmAnyRef_.p(),
            );
            let _gtest_ar_93 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_835, Message);
                    rt::temp!(t_837, AssertHelper);
                    Message::ctor(t_835.p());
                    let a_836 = t_835.live() as *const Message;
                    AssertHelper::ctor(
                        t_837.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        644,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_837.live(), a_836);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &Union(kWasmStringRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                &kWasmAnyRef.AsNonI31(),
            );
            let _gtest_ar_94 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_838, Message);
                    rt::temp!(t_840, AssertHelper);
                    Message::ctor(t_838.p());
                    let a_839 = t_838.live() as *const Message;
                    AssertHelper::ctor(
                        t_840.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        645,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_840.live(), a_839);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &Union(kWasmStringRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                &kWasmAnyRef.AsNonI31(),
            );
            let _gtest_ar_95 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_841, Message);
                    rt::temp!(t_843, AssertHelper);
                    Message::ctor(t_841.p());
                    let a_842 = t_841.live() as *const Message;
                    AssertHelper::ctor(
                        t_843.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        646,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_843.live(), a_842);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringRef.base.to_ValueType(), kWasmFuncRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_96 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_844, Message);
                    rt::temp!(t_846, AssertHelper);
                    Message::ctor(t_844.p());
                    let a_845 = t_844.live() as *const Message;
                    AssertHelper::ctor(
                        t_846.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_846.live(), a_845);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewIter, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringViewIter.base.to_ValueType(), kWasmStringRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_97 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_847, Message);
                    rt::temp!(t_849, AssertHelper);
                    Message::ctor(t_847.p());
                    let a_848 = t_847.live() as *const Message;
                    AssertHelper::ctor(
                        t_849.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_849.live(), a_848);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf8, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringViewWtf8.base.to_ValueType(), kWasmStringRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_98 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_850, Message);
                    rt::temp!(t_852, AssertHelper);
                    Message::ctor(t_850.p());
                    let a_851 = t_850.live() as *const Message;
                    AssertHelper::ctor(
                        t_852.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        649,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_852.live(), a_851);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf16, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringViewWtf16.base.to_ValueType(), kWasmStringRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_99 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_853, Message);
                    rt::temp!(t_855, AssertHelper);
                    Message::ctor(t_853.p());
                    let a_854 = t_853.live() as *const Message;
                    AssertHelper::ctor(
                        t_855.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        650,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_855.live(), a_854);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewIter, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringViewIter.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_100 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_856, Message);
                    rt::temp!(t_858, AssertHelper);
                    Message::ctor(t_856.p());
                    let a_857 = t_856.live() as *const Message;
                    AssertHelper::ctor(
                        t_858.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_858.live(), a_857);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf8, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringViewWtf8.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_101 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_859, Message);
                    rt::temp!(t_861, AssertHelper);
                    Message::ctor(t_859.p());
                    let a_860 = t_859.live() as *const Message;
                    AssertHelper::ctor(
                        t_861.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_861.live(), a_860);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStringViewWtf16, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStringViewWtf16.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_102 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_862, Message);
                    rt::temp!(t_864, AssertHelper);
                    Message::ctor(t_862.p());
                    let a_863 = t_862.live() as *const Message;
                    AssertHelper::ctor(
                        t_864.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_864.live(), a_863);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmNullFuncRef.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_103 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_865, Message);
                    rt::temp!(t_867, AssertHelper);
                    Message::ctor(t_865.p());
                    let a_866 = t_865.live() as *const Message;
                    AssertHelper::ctor(
                        t_867.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_867.live(), a_866);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmWaitqueueRef, kWasmNullWaitqueueRef, module1).type".as_ptr(),
                c"kWasmWaitqueueRef".as_ptr(),
                &Union(kWasmWaitqueueRef.base.to_ValueType(), kWasmNullWaitqueueRef.base.to_ValueType(), module1).type_,
                kWasmWaitqueueRef_.p(),
            );
            let _gtest_ar_104 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_868, Message);
                    rt::temp!(t_870, AssertHelper);
                    Message::ctor(t_868.p());
                    let a_869 = t_868.live() as *const Message;
                    AssertHelper::ctor(
                        t_870.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        655,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_870.live(), a_869);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmWaitqueueRef, kRefAnyShared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmWaitqueueRef.base.to_ValueType(), kRefAnyShared, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_105 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_871, Message);
                    rt::temp!(t_873, AssertHelper);
                    Message::ctor(t_871.p());
                    let a_872 = t_871.live() as *const Message;
                    AssertHelper::ctor(
                        t_873.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        656,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_873.live(), a_872);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExternRef.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_106 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_874, Message);
                    rt::temp!(t_876, AssertHelper);
                    Message::ctor(t_874.p());
                    let a_875 = t_874.live() as *const Message;
                    AssertHelper::ctor(
                        t_876.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_876.live(), a_875);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExternRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_107 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_877, Message);
                    rt::temp!(t_879, AssertHelper);
                    Message::ctor(t_877.p());
                    let a_878 = t_877.live() as *const Message;
                    AssertHelper::ctor(
                        t_879.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_879.live(), a_878);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmI31Ref.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExternRef.base.to_ValueType(), kWasmI31Ref.AsNonNull().base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_108 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_880, Message);
                    rt::temp!(t_882, AssertHelper);
                    Message::ctor(t_880.p());
                    let a_881 = t_880.live() as *const Message;
                    AssertHelper::ctor(
                        t_882.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_882.live(), a_881);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExternRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_109 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_883, Message);
                    rt::temp!(t_885, AssertHelper);
                    Message::ctor(t_883.p());
                    let a_884 = t_883.live() as *const Message;
                    AssertHelper::ctor(
                        t_885.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        661,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_885.live(), a_884);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExternRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_110 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_886, Message);
                    rt::temp!(t_888, AssertHelper);
                    Message::ctor(t_886.p());
                    let a_887 = t_886.live() as *const Message;
                    AssertHelper::ctor(
                        t_888.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        662,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_888.live(), a_887);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExternRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExternRef.base.to_ValueType(), kWasmFuncRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_111 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_889, Message);
                    rt::temp!(t_891, AssertHelper);
                    Message::ctor(t_889.p());
                    let a_890 = t_889.live() as *const Message;
                    AssertHelper::ctor(
                        t_891.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        663,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_891.live(), a_890);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullExternRef.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_112 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_892, Message);
                    rt::temp!(t_894, AssertHelper);
                    Message::ctor(t_892.p());
                    let a_893 = t_892.live() as *const Message;
                    AssertHelper::ctor(
                        t_894.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        664,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_894.live(), a_893);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullExternRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_113 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_895, Message);
                    rt::temp!(t_897, AssertHelper);
                    Message::ctor(t_895.p());
                    let a_896 = t_895.live() as *const Message;
                    AssertHelper::ctor(
                        t_897.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        665,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_897.live(), a_896);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullExternRef.base.to_ValueType(), kWasmI31Ref.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_114 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_898, Message);
                    rt::temp!(t_900, AssertHelper);
                    Message::ctor(t_898.p());
                    let a_899 = t_898.live() as *const Message;
                    AssertHelper::ctor(
                        t_900.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_900.live(), a_899);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullExternRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_115 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_901, Message);
                    rt::temp!(t_903, AssertHelper);
                    Message::ctor(t_901.p());
                    let a_902 = t_901.live() as *const Message;
                    AssertHelper::ctor(
                        t_903.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_903.live(), a_902);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullExternRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_116 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_904, Message);
                    rt::temp!(t_906, AssertHelper);
                    Message::ctor(t_904.p());
                    let a_905 = t_904.live() as *const Message;
                    AssertHelper::ctor(
                        t_906.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        668,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_906.live(), a_905);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmExternRef, module1).type".as_ptr(),
                c"kWasmNullExternRef".as_ptr(),
                &Intersection(kWasmNullExternRef.base.to_ValueType(), kWasmExternRef.base.to_ValueType(), module1)
                    .type_,
                kWasmNullExternRef_.p(),
            );
            let _gtest_ar_117 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_907, Message);
                    rt::temp!(t_909, AssertHelper);
                    Message::ctor(t_907.p());
                    let a_908 = t_907.live() as *const Message;
                    AssertHelper::ctor(
                        t_909.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_909.live(), a_908);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullExternRef, kWasmExternRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    kWasmNullExternRef.base.to_ValueType(),
                    kWasmExternRef.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_118 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_910, Message);
                    rt::temp!(t_912, AssertHelper);
                    Message::ctor(t_910.p());
                    let a_911 = t_910.live() as *const Message;
                    AssertHelper::ctor(
                        t_912.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        670,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_912.live(), a_911);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmRefNullExternString.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_119 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_913, Message);
                    rt::temp!(t_915, AssertHelper);
                    Message::ctor(t_913.p());
                    let a_914 = t_913.live() as *const Message;
                    AssertHelper::ctor(
                        t_915.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        671,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_915.live(), a_914);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmAnyRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmRefNullExternString.base.to_ValueType(), kWasmAnyRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_120 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_916, Message);
                    rt::temp!(t_918, AssertHelper);
                    Message::ctor(t_916.p());
                    let a_917 = t_916.live() as *const Message;
                    AssertHelper::ctor(
                        t_918.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        672,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_918.live(), a_917);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmFuncRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    kWasmRefNullExternString.base.to_ValueType(),
                    kWasmFuncRef.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_121 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_919, Message);
                    rt::temp!(t_921, AssertHelper);
                    Message::ctor(t_919.p());
                    let a_920 = t_919.live() as *const Message;
                    AssertHelper::ctor(
                        t_921.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        673,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_921.live(), a_920);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmRefNullExternString.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_122 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_922, Message);
                    rt::temp!(t_924, AssertHelper);
                    Message::ctor(t_922.p());
                    let a_923 = t_922.live() as *const Message;
                    AssertHelper::ctor(
                        t_924.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        674,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_924.live(), a_923);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmNullExternRef".as_ptr(),
                &Intersection(
                    kWasmRefNullExternString.base.to_ValueType(),
                    kWasmNullExternRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmNullExternRef_.p(),
            );
            let _gtest_ar_123 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_925, Message);
                    rt::temp!(t_927, AssertHelper);
                    Message::ctor(t_925.p());
                    let a_926 = t_925.live() as *const Message;
                    AssertHelper::ctor(
                        t_927.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        676,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_927.live(), a_926);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString.AsNonNull(), kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    kWasmRefNullExternString.AsNonNull().base.to_ValueType(),
                    kWasmNullExternRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_124 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_928, Message);
                    rt::temp!(t_930, AssertHelper);
                    Message::ctor(t_928.p());
                    let a_929 = t_928.live() as *const Message;
                    AssertHelper::ctor(
                        t_930.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        678,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_930.live(), a_929);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmExternRef, module1).type".as_ptr(),
                c"kWasmRefNullExternString".as_ptr(),
                &Intersection(
                    kWasmRefNullExternString.base.to_ValueType(),
                    kWasmExternRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmRefNullExternString_.p(),
            );
            let _gtest_ar_125 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_931, Message);
                    rt::temp!(t_933, AssertHelper);
                    Message::ctor(t_931.p());
                    let a_932 = t_931.live() as *const Message;
                    AssertHelper::ctor(
                        t_933.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        680,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_933.live(), a_932);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmRefNullExternString, kWasmExternRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmRefNullExternString.AsNonNull()".as_ptr(),
                &Intersection(
                    kWasmRefNullExternString.base.to_ValueType(),
                    kWasmExternRef.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                &kWasmRefNullExternString.AsNonNull(),
            );
            let _gtest_ar_126 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_934, Message);
                    rt::temp!(t_936, AssertHelper);
                    Message::ctor(t_934.p());
                    let a_935 = t_934.live() as *const Message;
                    AssertHelper::ctor(
                        t_936.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        682,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_936.live(), a_935);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmWaitqueueRef, kWasmNullWaitqueueRef, module1).type".as_ptr(),
                c"kWasmNullWaitqueueRef".as_ptr(),
                &Intersection(
                    kWasmWaitqueueRef.base.to_ValueType(),
                    kWasmNullWaitqueueRef.base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmNullWaitqueueRef_.p(),
            );
            let _gtest_ar_127 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_937, Message);
                    rt::temp!(t_939, AssertHelper);
                    Message::ctor(t_937.p());
                    let a_938 = t_937.live() as *const Message;
                    AssertHelper::ctor(
                        t_939.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        683,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_939.live(), a_938);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmWaitqueueRef, kRefAnyShared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmWaitqueueRef.base.to_ValueType(), kRefAnyShared, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_128 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_940, Message);
                    rt::temp!(t_942, AssertHelper);
                    Message::ctor(t_940.p());
                    let a_941 = t_940.live() as *const Message;
                    AssertHelper::ctor(
                        t_942.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        684,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_942.live(), a_941);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_129 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_943, Message);
                    rt::temp!(t_945, AssertHelper);
                    Message::ctor(t_943.p());
                    let a_944 = t_943.live() as *const Message;
                    AssertHelper::ctor(
                        t_945.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        686,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_945.live(), a_944);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_130 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_946, Message);
                    rt::temp!(t_948, AssertHelper);
                    Message::ctor(t_946.p());
                    let a_947 = t_946.live() as *const Message;
                    AssertHelper::ctor(
                        t_948.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        687,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_948.live(), a_947);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmI31Ref.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), kWasmI31Ref.AsNonNull().base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_131 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_949, Message);
                    rt::temp!(t_951, AssertHelper);
                    Message::ctor(t_949.p());
                    let a_950 = t_949.live() as *const Message;
                    AssertHelper::ctor(
                        t_951.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        688,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_951.live(), a_950);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_132 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_952, Message);
                    rt::temp!(t_954, AssertHelper);
                    Message::ctor(t_952.p());
                    let a_953 = t_952.live() as *const Message;
                    AssertHelper::ctor(
                        t_954.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        689,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_954.live(), a_953);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_133 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_955, Message);
                    rt::temp!(t_957, AssertHelper);
                    Message::ctor(t_955.p());
                    let a_956 = t_955.live() as *const Message;
                    AssertHelper::ctor(
                        t_957.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        690,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_957.live(), a_956);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), kWasmNullExternRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_134 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_958, Message);
                    rt::temp!(t_960, AssertHelper);
                    Message::ctor(t_958.p());
                    let a_959 = t_958.live() as *const Message;
                    AssertHelper::ctor(
                        t_960.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        691,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_960.live(), a_959);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmEqRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmEqRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_135 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_961, Message);
                    rt::temp!(t_963, AssertHelper);
                    Message::ctor(t_961.p());
                    let a_962 = t_961.live() as *const Message;
                    AssertHelper::ctor(
                        t_963.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        692,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_963.live(), a_962);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_136 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_964, Message);
                    rt::temp!(t_966, AssertHelper);
                    Message::ctor(t_964.p());
                    let a_965 = t_964.live() as *const Message;
                    AssertHelper::ctor(
                        t_966.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        693,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_966.live(), a_965);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmI31Ref.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_137 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_967, Message);
                    rt::temp!(t_969, AssertHelper);
                    Message::ctor(t_967.p());
                    let a_968 = t_967.live() as *const Message;
                    AssertHelper::ctor(
                        t_969.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        694,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_969.live(), a_968);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_138 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_970, Message);
                    rt::temp!(t_972, AssertHelper);
                    Message::ctor(t_970.p());
                    let a_971 = t_970.live() as *const Message;
                    AssertHelper::ctor(
                        t_972.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_972.live(), a_971);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_139 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_973, Message);
                    rt::temp!(t_975, AssertHelper);
                    Message::ctor(t_973.p());
                    let a_974 = t_973.live() as *const Message;
                    AssertHelper::ctor(
                        t_975.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        696,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_975.live(), a_974);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmNullFuncRef".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmFuncRef.base.to_ValueType(), module1).type_,
                kWasmNullFuncRef_.p(),
            );
            let _gtest_ar_140 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_976, Message);
                    rt::temp!(t_978, AssertHelper);
                    Message::ctor(t_976.p());
                    let a_977 = t_976.live() as *const Message;
                    AssertHelper::ctor(
                        t_978.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        697,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_978.live(), a_977);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmFuncRef.AsNonNull(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    kWasmNullFuncRef.base.to_ValueType(),
                    kWasmFuncRef.AsNonNull().base.to_ValueType(),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_141 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_979, Message);
                    rt::temp!(t_981, AssertHelper);
                    Message::ctor(t_979.p());
                    let a_980 = t_979.live() as *const Message;
                    AssertHelper::ctor(
                        t_981.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        698,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_981.live(), a_980);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, kWasmNullExternRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), kWasmNullExternRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_142 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_982, Message);
                    rt::temp!(t_984, AssertHelper);
                    Message::ctor(t_982.p());
                    let a_983 = t_982.live() as *const Message;
                    AssertHelper::ctor(
                        t_984.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        699,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_984.live(), a_983);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmStructRef_.p(),
            );
            let _gtest_ar_143 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_985, Message);
                    rt::temp!(t_987, AssertHelper);
                    Message::ctor(t_985.p());
                    let a_986 = t_985.live() as *const Message;
                    AssertHelper::ctor(
                        t_987.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        701,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_987.live(), a_986);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmI31Ref".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), kWasmI31Ref.base.to_ValueType(), module1).type_,
                kWasmI31Ref_.p(),
            );
            let _gtest_ar_144 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_988, Message);
                    rt::temp!(t_990, AssertHelper);
                    Message::ctor(t_988.p());
                    let a_989 = t_988.live() as *const Message;
                    AssertHelper::ctor(
                        t_990.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        702,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_990.live(), a_989);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmArrayRef_.p(),
            );
            let _gtest_ar_145 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_991, Message);
                    rt::temp!(t_993, AssertHelper);
                    Message::ctor(t_991.p());
                    let a_992 = t_991.live() as *const Message;
                    AssertHelper::ctor(
                        t_993.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        703,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_993.live(), a_992);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_146 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_994, Message);
                    rt::temp!(t_996, AssertHelper);
                    Message::ctor(t_994.p());
                    let a_995 = t_994.live() as *const Message;
                    AssertHelper::ctor(
                        t_996.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        704,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_996.live(), a_995);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, kWasmFuncRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), kWasmFuncRef.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_147 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_997, Message);
                    rt::temp!(t_999, AssertHelper);
                    Message::ctor(t_997.p());
                    let a_998 = t_997.live() as *const Message;
                    AssertHelper::ctor(
                        t_999.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        705,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_999.live(), a_998);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmI31Ref, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), kWasmI31Ref.base.to_ValueType(), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_148 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1000, Message);
                    rt::temp!(t_1002, AssertHelper);
                    Message::ctor(t_1000.p());
                    let a_1001 = t_1000.live() as *const Message;
                    AssertHelper::ctor(
                        t_1002.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        706,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1002.live(), a_1001);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_149 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1003, Message);
                    rt::temp!(t_1005, AssertHelper);
                    Message::ctor(t_1003.p());
                    let a_1004 = t_1003.live() as *const Message;
                    AssertHelper::ctor(
                        t_1005.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        707,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1005.live(), a_1004);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmNullRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_150 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1006, Message);
                    rt::temp!(t_1008, AssertHelper);
                    Message::ctor(t_1006.p());
                    let a_1007 = t_1006.live() as *const Message;
                    AssertHelper::ctor(
                        t_1008.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        708,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1008.live(), a_1007);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, kWasmArrayRef, module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmI31Ref.base.to_ValueType(), kWasmArrayRef.base.to_ValueType(), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_151 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1009, Message);
                    rt::temp!(t_1011, AssertHelper);
                    Message::ctor(t_1009.p());
                    let a_1010 = t_1009.live() as *const Message;
                    AssertHelper::ctor(
                        t_1011.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        709,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1011.live(), a_1010);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref.AsNonNull(), kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmI31Ref.AsNonNull().base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_152 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1012, Message);
                    rt::temp!(t_1014, AssertHelper);
                    Message::ctor(t_1012.p());
                    let a_1013 = t_1012.live() as *const Message;
                    AssertHelper::ctor(
                        t_1014.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        710,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1014.live(), a_1013);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef.AsNonNull(), kWasmNullRef, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmArrayRef.AsNonNull().base.to_ValueType(), kWasmNullRef.base.to_ValueType(), module1)
                    .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_153 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1015, Message);
                    rt::temp!(t_1017, AssertHelper);
                    Message::ctor(t_1015.p());
                    let a_1016 = t_1015.live() as *const Message;
                    AssertHelper::ctor(
                        t_1017.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        711,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1017.live(), a_1016);
                }
            }
        }
        let struct_type = refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        let array_type = refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        let function_type = refF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        // Abstract vs indexed types.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, function_type, module1).type".as_ptr(),
                c"kWasmFuncRef".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), function_type, module1).type_,
                kWasmFuncRef_.p(),
            );
            let _gtest_ar_154 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1018, Message);
                    rt::temp!(t_1020, AssertHelper);
                    Message::ctor(t_1018.p());
                    let a_1019 = t_1018.live() as *const Message;
                    AssertHelper::ctor(
                        t_1020.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        718,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1020.live(), a_1019);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_155 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1021, Message);
                    rt::temp!(t_1023, AssertHelper);
                    Message::ctor(t_1021.p());
                    let a_1022 = t_1021.live() as *const Message;
                    AssertHelper::ctor(
                        t_1023.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        719,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1023.live(), a_1022);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmFuncRef.base.to_ValueType(), array_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_156 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1024, Message);
                    rt::temp!(t_1026, AssertHelper);
                    Message::ctor(t_1024.p());
                    let a_1025 = t_1024.live() as *const Message;
                    AssertHelper::ctor(
                        t_1026.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        720,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1026.live(), a_1025);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_157 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1027, Message);
                    rt::temp!(t_1029, AssertHelper);
                    Message::ctor(t_1027.p());
                    let a_1028 = t_1027.live() as *const Message;
                    AssertHelper::ctor(
                        t_1029.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        721,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1029.live(), a_1028);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_158 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1030, Message);
                    rt::temp!(t_1032, AssertHelper);
                    Message::ctor(t_1030.p());
                    let a_1031 = t_1030.live() as *const Message;
                    AssertHelper::ctor(
                        t_1032.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        722,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1032.live(), a_1031);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(kWasmFuncRef, function_type, module1).type".as_ptr(),
                c"function_type".as_ptr(),
                &Intersection(kWasmFuncRef.base.to_ValueType(), function_type, module1).type_,
                &raw const function_type,
            );
            let _gtest_ar_159 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1033, Message);
                    rt::temp!(t_1035, AssertHelper);
                    Message::ctor(t_1033.p());
                    let a_1034 = t_1033.live() as *const Message;
                    AssertHelper::ctor(
                        t_1035.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        723,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1035.live(), a_1034);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmExnRef, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmExnRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_160 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1036, Message);
                    rt::temp!(t_1038, AssertHelper);
                    Message::ctor(t_1036.p());
                    let a_1037 = t_1036.live() as *const Message;
                    AssertHelper::ctor(
                        t_1038.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        725,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1038.live(), a_1037);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmExnRef, array_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmExnRef.base.to_ValueType(), array_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_161 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1039, Message);
                    rt::temp!(t_1041, AssertHelper);
                    Message::ctor(t_1039.p());
                    let a_1040 = t_1039.live() as *const Message;
                    AssertHelper::ctor(
                        t_1041.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        726,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1041.live(), a_1040);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmExnRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmExnRef.base.to_ValueType(), function_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_162 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1042, Message);
                    rt::temp!(t_1044, AssertHelper);
                    Message::ctor(t_1042.p());
                    let a_1043 = t_1042.live() as *const Message;
                    AssertHelper::ctor(
                        t_1044.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        727,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1044.live(), a_1043);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExnRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExnRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_163 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1045, Message);
                    rt::temp!(t_1047, AssertHelper);
                    Message::ctor(t_1045.p());
                    let a_1046 = t_1045.live() as *const Message;
                    AssertHelper::ctor(
                        t_1047.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        728,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1047.live(), a_1046);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExnRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExnRef.base.to_ValueType(), array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_164 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1048, Message);
                    rt::temp!(t_1050, AssertHelper);
                    Message::ctor(t_1048.p());
                    let a_1049 = t_1048.live() as *const Message;
                    AssertHelper::ctor(
                        t_1050.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1050.live(), a_1049);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmExnRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmExnRef.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_165 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1051, Message);
                    rt::temp!(t_1053, AssertHelper);
                    Message::ctor(t_1051.p());
                    let a_1052 = t_1051.live() as *const Message;
                    AssertHelper::ctor(
                        t_1053.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        730,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1053.live(), a_1052);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, function_type, module1).type".as_ptr(),
                c"function_type.AsNullable()".as_ptr(),
                &Union(kWasmNullFuncRef.base.to_ValueType(), function_type, module1).type_,
                &function_type.AsNullable(kNullable),
            );
            let _gtest_ar_166 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1054, Message);
                    rt::temp!(t_1056, AssertHelper);
                    Message::ctor(t_1054.p());
                    let a_1055 = t_1054.live() as *const Message;
                    AssertHelper::ctor(
                        t_1056.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        732,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1056.live(), a_1055);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmNullFuncRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_167 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1057, Message);
                    rt::temp!(t_1059, AssertHelper);
                    Message::ctor(t_1057.p());
                    let a_1058 = t_1057.live() as *const Message;
                    AssertHelper::ctor(
                        t_1059.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        733,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1059.live(), a_1058);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmNullFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmNullFuncRef.base.to_ValueType(), array_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_168 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1060, Message);
                    rt::temp!(t_1062, AssertHelper);
                    Message::ctor(t_1060.p());
                    let a_1061 = t_1060.live() as *const Message;
                    AssertHelper::ctor(
                        t_1062.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        734,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1062.live(), a_1061);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_169 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1063, Message);
                    rt::temp!(t_1065, AssertHelper);
                    Message::ctor(t_1063.p());
                    let a_1064 = t_1063.live() as *const Message;
                    AssertHelper::ctor(
                        t_1065.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        735,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1065.live(), a_1064);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, struct_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), struct_type.AsNullable(kNullable), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_170 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1066, Message);
                    rt::temp!(t_1068, AssertHelper);
                    Message::ctor(t_1066.p());
                    let a_1067 = t_1066.live() as *const Message;
                    AssertHelper::ctor(
                        t_1068.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1068.live(), a_1067);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_171 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1069, Message);
                    rt::temp!(t_1071, AssertHelper);
                    Message::ctor(t_1069.p());
                    let a_1070 = t_1069.live() as *const Message;
                    AssertHelper::ctor(
                        t_1071.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        737,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1071.live(), a_1070);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, array_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), array_type.AsNullable(kNullable), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_172 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1072, Message);
                    rt::temp!(t_1074, AssertHelper);
                    Message::ctor(t_1072.p());
                    let a_1073 = t_1072.live() as *const Message;
                    AssertHelper::ctor(
                        t_1074.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        738,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1074.live(), a_1073);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_173 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1075, Message);
                    rt::temp!(t_1077, AssertHelper);
                    Message::ctor(t_1075.p());
                    let a_1076 = t_1075.live() as *const Message;
                    AssertHelper::ctor(
                        t_1077.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1077.live(), a_1076);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullFuncRef, function_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmNullFuncRef".as_ptr(),
                &Intersection(kWasmNullFuncRef.base.to_ValueType(), function_type.AsNullable(kNullable), module1).type_,
                kWasmNullFuncRef_.p(),
            );
            let _gtest_ar_174 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1078, Message);
                    rt::temp!(t_1080, AssertHelper);
                    Message::ctor(t_1078.p());
                    let a_1079 = t_1078.live() as *const Message;
                    AssertHelper::ctor(
                        t_1080.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        740,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1080.live(), a_1079);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, struct_type, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &Union(kWasmEqRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmEqRef_.p(),
            );
            let _gtest_ar_175 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1081, Message);
                    rt::temp!(t_1083, AssertHelper);
                    Message::ctor(t_1081.p());
                    let a_1082 = t_1081.live() as *const Message;
                    AssertHelper::ctor(
                        t_1083.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        742,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1083.live(), a_1082);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmEqRef, array_type, module1).type".as_ptr(),
                c"kWasmEqRef".as_ptr(),
                &Union(kWasmEqRef.base.to_ValueType(), array_type, module1).type_,
                kWasmEqRef_.p(),
            );
            let _gtest_ar_176 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1084, Message);
                    rt::temp!(t_1086, AssertHelper);
                    Message::ctor(t_1084.p());
                    let a_1085 = t_1084.live() as *const Message;
                    AssertHelper::ctor(
                        t_1086.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        743,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1086.live(), a_1085);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, struct_type, module1).type".as_ptr(),
                c"struct_type".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), struct_type, module1).type_,
                &raw const struct_type,
            );
            let _gtest_ar_177 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1087, Message);
                    rt::temp!(t_1089, AssertHelper);
                    Message::ctor(t_1087.p());
                    let a_1088 = t_1087.live() as *const Message;
                    AssertHelper::ctor(
                        t_1089.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1089.live(), a_1088);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, array_type, module1).type".as_ptr(),
                c"array_type".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), array_type, module1).type_,
                &raw const array_type,
            );
            let _gtest_ar_178 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1090, Message);
                    rt::temp!(t_1092, AssertHelper);
                    Message::ctor(t_1090.p());
                    let a_1091 = t_1090.live() as *const Message;
                    AssertHelper::ctor(
                        t_1092.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1092.live(), a_1091);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmEqRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmEqRef.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_179 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1093, Message);
                    rt::temp!(t_1095, AssertHelper);
                    Message::ctor(t_1093.p());
                    let a_1094 = t_1093.live() as *const Message;
                    AssertHelper::ctor(
                        t_1095.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1095.live(), a_1094);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, struct_type, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmStructRef_.p(),
            );
            let _gtest_ar_180 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1096, Message);
                    rt::temp!(t_1098, AssertHelper);
                    Message::ctor(t_1096.p());
                    let a_1097 = t_1096.live() as *const Message;
                    AssertHelper::ctor(
                        t_1098.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        748,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1098.live(), a_1097);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, array_type, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonI31()".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), array_type, module1).type_,
                &kWasmEqRef.AsNonI31(),
            );
            let _gtest_ar_181 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1099, Message);
                    rt::temp!(t_1101, AssertHelper);
                    Message::ctor(t_1099.p());
                    let a_1100 = t_1099.live() as *const Message;
                    AssertHelper::ctor(
                        t_1101.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        749,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1101.live(), a_1100);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), function_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_182 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1102, Message);
                    rt::temp!(t_1104, AssertHelper);
                    Message::ctor(t_1102.p());
                    let a_1103 = t_1102.live() as *const Message;
                    AssertHelper::ctor(
                        t_1104.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1104.live(), a_1103);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, struct_type, module1).type".as_ptr(),
                c"struct_type".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), struct_type, module1).type_,
                &raw const struct_type,
            );
            let _gtest_ar_183 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1105, Message);
                    rt::temp!(t_1107, AssertHelper);
                    Message::ctor(t_1105.p());
                    let a_1106 = t_1105.live() as *const Message;
                    AssertHelper::ctor(
                        t_1107.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        751,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1107.live(), a_1106);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_184 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1108, Message);
                    rt::temp!(t_1110, AssertHelper);
                    Message::ctor(t_1108.p());
                    let a_1109 = t_1108.live() as *const Message;
                    AssertHelper::ctor(
                        t_1110.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        752,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1110.live(), a_1109);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_185 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1111, Message);
                    rt::temp!(t_1113, AssertHelper);
                    Message::ctor(t_1111.p());
                    let a_1112 = t_1111.live() as *const Message;
                    AssertHelper::ctor(
                        t_1113.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        753,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1113.live(), a_1112);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref, struct_type, module1).type".as_ptr(),
                c"struct_type.AsNullable().AsCanBeI31()".as_ptr(),
                &Union(kWasmI31Ref.base.to_ValueType(), struct_type, module1).type_,
                &struct_type.AsNullable(kNullable).AsCanBeI31(true),
            );
            let _gtest_ar_186 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1114, Message);
                    rt::temp!(t_1116, AssertHelper);
                    Message::ctor(t_1114.p());
                    let a_1115 = t_1114.live() as *const Message;
                    AssertHelper::ctor(
                        t_1116.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1116.live(), a_1115);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(kWasmI31Ref, array_type, module1).type".as_ptr(),
                c"array_type.AsNullable().AsCanBeI31()".as_ptr(),
                &Union(kWasmI31Ref.base.to_ValueType(), array_type, module1).type_,
                &array_type.AsNullable(kNullable).AsCanBeI31(true),
            );
            let _gtest_ar_187 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1117, Message);
                    rt::temp!(t_1119, AssertHelper);
                    Message::ctor(t_1117.p());
                    let a_1118 = t_1117.live() as *const Message;
                    AssertHelper::ctor(
                        t_1119.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        756,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1119.live(), a_1118);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmI31Ref.base.to_ValueType(), struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_188 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1120, Message);
                    rt::temp!(t_1122, AssertHelper);
                    Message::ctor(t_1120.p());
                    let a_1121 = t_1120.live() as *const Message;
                    AssertHelper::ctor(
                        t_1122.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        757,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1122.live(), a_1121);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmI31Ref.base.to_ValueType(), array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_189 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1123, Message);
                    rt::temp!(t_1125, AssertHelper);
                    Message::ctor(t_1123.p());
                    let a_1124 = t_1123.live() as *const Message;
                    AssertHelper::ctor(
                        t_1125.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        758,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1125.live(), a_1124);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmI31Ref, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmI31Ref.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_190 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1126, Message);
                    rt::temp!(t_1128, AssertHelper);
                    Message::ctor(t_1126.p());
                    let a_1127 = t_1126.live() as *const Message;
                    AssertHelper::ctor(
                        t_1128.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        759,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1128.live(), a_1127);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, struct_type, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonI31()".as_ptr(),
                &Union(kWasmArrayRef.base.to_ValueType(), struct_type, module1).type_,
                &kWasmEqRef.AsNonI31(),
            );
            let _gtest_ar_191 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1129, Message);
                    rt::temp!(t_1131, AssertHelper);
                    Message::ctor(t_1129.p());
                    let a_1130 = t_1129.live() as *const Message;
                    AssertHelper::ctor(
                        t_1131.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        761,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1131.live(), a_1130);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, array_type, module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &Union(kWasmArrayRef.base.to_ValueType(), array_type, module1).type_,
                kWasmArrayRef_.p(),
            );
            let _gtest_ar_192 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1132, Message);
                    rt::temp!(t_1134, AssertHelper);
                    Message::ctor(t_1132.p());
                    let a_1133 = t_1132.live() as *const Message;
                    AssertHelper::ctor(
                        t_1134.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        762,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1134.live(), a_1133);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmArrayRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmArrayRef.base.to_ValueType(), function_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_193 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1135, Message);
                    rt::temp!(t_1137, AssertHelper);
                    Message::ctor(t_1135.p());
                    let a_1136 = t_1135.live() as *const Message;
                    AssertHelper::ctor(
                        t_1137.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        763,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1137.live(), a_1136);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmArrayRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_194 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1138, Message);
                    rt::temp!(t_1140, AssertHelper);
                    Message::ctor(t_1138.p());
                    let a_1139 = t_1138.live() as *const Message;
                    AssertHelper::ctor(
                        t_1140.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        764,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1140.live(), a_1139);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef, array_type, module1).type".as_ptr(),
                c"array_type".as_ptr(),
                &Intersection(kWasmArrayRef.base.to_ValueType(), array_type, module1).type_,
                &raw const array_type,
            );
            let _gtest_ar_195 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1141, Message);
                    rt::temp!(t_1143, AssertHelper);
                    Message::ctor(t_1141.p());
                    let a_1142 = t_1141.live() as *const Message;
                    AssertHelper::ctor(
                        t_1143.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        765,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1143.live(), a_1142);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmArrayRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmArrayRef.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_196 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1144, Message);
                    rt::temp!(t_1146, AssertHelper);
                    Message::ctor(t_1144.p());
                    let a_1145 = t_1144.live() as *const Message;
                    AssertHelper::ctor(
                        t_1146.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        766,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1146.live(), a_1145);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(kWasmNullRef, struct_type, module1).type".as_ptr(),
                c"struct_type.AsNullable()".as_ptr(),
                &Union(kWasmNullRef.base.to_ValueType(), struct_type, module1).type_,
                &struct_type.AsNullable(kNullable),
            );
            let _gtest_ar_197 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1147, Message);
                    rt::temp!(t_1149, AssertHelper);
                    Message::ctor(t_1147.p());
                    let a_1148 = t_1147.live() as *const Message;
                    AssertHelper::ctor(
                        t_1149.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        768,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1149.live(), a_1148);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(kWasmNullRef, array_type, module1).type".as_ptr(),
                c"array_type.AsNullable()".as_ptr(),
                &Union(kWasmNullRef.base.to_ValueType(), array_type, module1).type_,
                &array_type.AsNullable(kNullable),
            );
            let _gtest_ar_198 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1150, Message);
                    rt::temp!(t_1152, AssertHelper);
                    Message::ctor(t_1150.p());
                    let a_1151 = t_1150.live() as *const Message;
                    AssertHelper::ctor(
                        t_1152.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        769,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1152.live(), a_1151);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmNullRef, function_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(kWasmNullRef.base.to_ValueType(), function_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_199 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1153, Message);
                    rt::temp!(t_1155, AssertHelper);
                    Message::ctor(t_1153.p());
                    let a_1154 = t_1153.live() as *const Message;
                    AssertHelper::ctor(
                        t_1155.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        770,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1155.live(), a_1154);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullRef.base.to_ValueType(), struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_200 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1156, Message);
                    rt::temp!(t_1158, AssertHelper);
                    Message::ctor(t_1156.p());
                    let a_1157 = t_1156.live() as *const Message;
                    AssertHelper::ctor(
                        t_1158.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1158.live(), a_1157);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullRef.base.to_ValueType(), array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_201 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1159, Message);
                    rt::temp!(t_1161, AssertHelper);
                    Message::ctor(t_1159.p());
                    let a_1160 = t_1159.live() as *const Message;
                    AssertHelper::ctor(
                        t_1161.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        772,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1161.live(), a_1160);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullRef.base.to_ValueType(), function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_202 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1162, Message);
                    rt::temp!(t_1164, AssertHelper);
                    Message::ctor(t_1162.p());
                    let a_1163 = t_1162.live() as *const Message;
                    AssertHelper::ctor(
                        t_1164.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1164.live(), a_1163);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, struct_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmNullRef.base.to_ValueType(), struct_type.AsNullable(kNullable), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_203 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1165, Message);
                    rt::temp!(t_1167, AssertHelper);
                    Message::ctor(t_1165.p());
                    let a_1166 = t_1165.live() as *const Message;
                    AssertHelper::ctor(
                        t_1167.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        774,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1167.live(), a_1166);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, array_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &Intersection(kWasmNullRef.base.to_ValueType(), array_type.AsNullable(kNullable), module1).type_,
                kWasmNullRef_.p(),
            );
            let _gtest_ar_204 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1168, Message);
                    rt::temp!(t_1170, AssertHelper);
                    Message::ctor(t_1168.p());
                    let a_1169 = t_1168.live() as *const Message;
                    AssertHelper::ctor(
                        t_1170.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        775,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1170.live(), a_1169);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmNullRef, function_type.AsNullable(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(kWasmNullRef.base.to_ValueType(), function_type.AsNullable(kNullable), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_205 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1171, Message);
                    rt::temp!(t_1173, AssertHelper);
                    Message::ctor(t_1171.p());
                    let a_1172 = t_1171.live() as *const Message;
                    AssertHelper::ctor(
                        t_1173.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1173.live(), a_1172);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(struct_type, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &Union(struct_type, kWasmStringRef.base.to_ValueType(), module1).type_,
                &kWasmAnyRef.AsNonI31(),
            );
            let _gtest_ar_206 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1174, Message);
                    rt::temp!(t_1176, AssertHelper);
                    Message::ctor(t_1174.p());
                    let a_1175 = t_1174.live() as *const Message;
                    AssertHelper::ctor(
                        t_1176.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        778,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1176.live(), a_1175);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(array_type, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmAnyRef.AsNonI31()".as_ptr(),
                &Union(array_type, kWasmStringRef.base.to_ValueType(), module1).type_,
                &kWasmAnyRef.AsNonI31(),
            );
            let _gtest_ar_207 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1177, Message);
                    rt::temp!(t_1179, AssertHelper);
                    Message::ctor(t_1177.p());
                    let a_1178 = t_1177.live() as *const Message;
                    AssertHelper::ctor(
                        t_1179.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        779,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1179.live(), a_1178);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(function_type, kWasmStringRef, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(function_type, kWasmStringRef.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_208 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1180, Message);
                    rt::temp!(t_1182, AssertHelper);
                    Message::ctor(t_1180.p());
                    let a_1181 = t_1180.live() as *const Message;
                    AssertHelper::ctor(
                        t_1182.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        780,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1182.live(), a_1181);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(struct_type, kWasmRefNullExternString, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(struct_type, kWasmRefNullExternString.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_209 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1183, Message);
                    rt::temp!(t_1185, AssertHelper);
                    Message::ctor(t_1183.p());
                    let a_1184 = t_1183.live() as *const Message;
                    AssertHelper::ctor(
                        t_1185.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        782,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1185.live(), a_1184);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(array_type, kWasmRefNullExternString, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(array_type, kWasmRefNullExternString.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_210 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1186, Message);
                    rt::temp!(t_1188, AssertHelper);
                    Message::ctor(t_1186.p());
                    let a_1187 = t_1186.live() as *const Message;
                    AssertHelper::ctor(
                        t_1188.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        783,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1188.live(), a_1187);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(function_type, kWasmRefNullExternString, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(function_type, kWasmRefNullExternString.base.to_ValueType(), module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_211 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1189, Message);
                    rt::temp!(t_1191, AssertHelper);
                    Message::ctor(t_1189.p());
                    let a_1190 = t_1189.live() as *const Message;
                    AssertHelper::ctor(
                        t_1191.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        784,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1191.live(), a_1190);
                }
            }
        }
        // Indexed types of different kinds.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(struct_type, array_type, module1).type".as_ptr(),
                c"kRefEq.AsNonI31()".as_ptr(),
                &Union(struct_type, array_type, module1).type_,
                &kRefEq.AsNonI31(),
            );
            let _gtest_ar_212 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1192, Message);
                    rt::temp!(t_1194, AssertHelper);
                    Message::ctor(t_1192.p());
                    let a_1193 = t_1192.live() as *const Message;
                    AssertHelper::ctor(
                        t_1194.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        787,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1194.live(), a_1193);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(struct_type, array_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(struct_type, array_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_213 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1195, Message);
                    rt::temp!(t_1197, AssertHelper);
                    Message::ctor(t_1195.p());
                    let a_1196 = t_1195.live() as *const Message;
                    AssertHelper::ctor(
                        t_1197.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        788,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1197.live(), a_1196);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(struct_type, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(struct_type, function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_214 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1198, Message);
                    rt::temp!(t_1200, AssertHelper);
                    Message::ctor(t_1198.p());
                    let a_1199 = t_1198.live() as *const Message;
                    AssertHelper::ctor(
                        t_1200.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        789,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1200.live(), a_1199);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(array_type, function_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(array_type, function_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_215 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1201, Message);
                    rt::temp!(t_1203, AssertHelper);
                    Message::ctor(t_1201.p());
                    let a_1202 = t_1201.live() as *const Message;
                    AssertHelper::ctor(
                        t_1203.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        790,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1203.live(), a_1202);
                }
            }
        }
        // Nullable vs. non-nullable.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(struct_type, struct_type.AsNullable(), module1).type".as_ptr(),
                c"struct_type.AsNullable()".as_ptr(),
                &Union(struct_type, struct_type.AsNullable(kNullable), module1).type_,
                &struct_type.AsNullable(kNullable),
            );
            let _gtest_ar_216 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1204, Message);
                    rt::temp!(t_1206, AssertHelper);
                    Message::ctor(t_1204.p());
                    let a_1205 = t_1204.live() as *const Message;
                    AssertHelper::ctor(
                        t_1206.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        793,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1206.live(), a_1205);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(struct_type, struct_type.AsNullable(), module1).type".as_ptr(),
                c"struct_type".as_ptr(),
                &Intersection(struct_type, struct_type.AsNullable(kNullable), module1).type_,
                &raw const struct_type,
            );
            let _gtest_ar_217 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1207, Message);
                    rt::temp!(t_1209, AssertHelper);
                    Message::ctor(t_1207.p());
                    let a_1208 = t_1207.live() as *const Message;
                    AssertHelper::ctor(
                        t_1209.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        794,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1209.live(), a_1208);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(kWasmStructRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &Union(kWasmStructRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmStructRef_.p(),
            );
            let _gtest_ar_218 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1210, Message);
                    rt::temp!(t_1212, AssertHelper);
                    Message::ctor(t_1210.p());
                    let a_1211 = t_1210.live() as *const Message;
                    AssertHelper::ctor(
                        t_1212.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        795,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1212.live(), a_1211);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(kWasmStructRef, kWasmStructRef, module1).type".as_ptr(),
                c"kWasmStructRef".as_ptr(),
                &Intersection(kWasmStructRef.base.to_ValueType(), kWasmStructRef.base.to_ValueType(), module1).type_,
                kWasmStructRef_.p(),
            );
            let _gtest_ar_219 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1213, Message);
                    rt::temp!(t_1215, AssertHelper);
                    Message::ctor(t_1213.p());
                    let a_1214 = t_1213.live() as *const Message;
                    AssertHelper::ctor(
                        t_1215.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1215.live(), a_1214);
                }
            }
        }
        // Concrete types of the same kind.
        // Subtyping relation.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refNullS(4), refS(1), module1).type".as_ptr(),
                c"refNullS(1)".as_ptr(),
                &Union(
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &refNullS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_220 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1216, Message);
                    rt::temp!(t_1218, AssertHelper);
                    Message::ctor(t_1216.p());
                    let a_1217 = t_1216.live() as *const Message;
                    AssertHelper::ctor(
                        t_1218.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        800,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1218.live(), a_1217);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refNullS(4), refS(1), module1).type".as_ptr(),
                c"refS(4)".as_ptr(),
                &Intersection(
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &refS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_221 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1219, Message);
                    rt::temp!(t_1221, AssertHelper);
                    Message::ctor(t_1219.p());
                    let a_1220 = t_1219.live() as *const Message;
                    AssertHelper::ctor(
                        t_1221.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1221.live(), a_1220);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refNullS(1), refNullS(4), module1).type".as_ptr(),
                c"refNullS(4)".as_ptr(),
                &Intersection(
                    refNullS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &refNullS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_222 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1222, Message);
                    rt::temp!(t_1224, AssertHelper);
                    Message::ctor(t_1222.p());
                    let a_1223 = t_1222.live() as *const Message;
                    AssertHelper::ctor(
                        t_1224.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        802,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1224.live(), a_1223);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refS(0), refS(1), module1).type".as_ptr(),
                c"refS(1)".as_ptr(),
                &Intersection(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_223 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1225, Message);
                    rt::temp!(t_1227, AssertHelper);
                    Message::ctor(t_1225.p());
                    let a_1226 = t_1225.live() as *const Message;
                    AssertHelper::ctor(
                        t_1227.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1227.live(), a_1226);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refS(0).AsExact(), refS(1), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_224 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1228, Message);
                    rt::temp!(t_1230, AssertHelper);
                    Message::ctor(t_1228.p());
                    let a_1229 = t_1228.live() as *const Message;
                    AssertHelper::ctor(
                        t_1230.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1230.live(), a_1229);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(refS(0), refS(1).AsExact(), module1).type".as_ptr(),
                c"refS(1).AsExact()".as_ptr(),
                &Intersection(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                &refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
            );
            let _gtest_ar_225 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1231, Message);
                    rt::temp!(t_1233, AssertHelper);
                    Message::ctor(t_1231.p());
                    let a_1232 = t_1231.live() as *const Message;
                    AssertHelper::ctor(
                        t_1233.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        805,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1233.live(), a_1232);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refS(0).AsExact(), refS(1).AsExact(), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_226 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1234, Message);
                    rt::temp!(t_1236, AssertHelper);
                    Message::ctor(t_1234.p());
                    let a_1235 = t_1234.live() as *const Message;
                    AssertHelper::ctor(
                        t_1236.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1236.live(), a_1235);
                }
            }
        }
        // Common ancestor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refS(4), refS(31), module1).type".as_ptr(),
                c"refS(1)".as_ptr(),
                &Union(
                    refS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(31, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            );
            let _gtest_ar_227 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1237, Message);
                    rt::temp!(t_1239, AssertHelper);
                    Message::ctor(t_1237.p());
                    let a_1238 = t_1237.live() as *const Message;
                    AssertHelper::ctor(
                        t_1239.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        808,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1239.live(), a_1238);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refS(4), refS(31), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refS(4, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(31, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_228 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1240, Message);
                    rt::temp!(t_1242, AssertHelper);
                    Message::ctor(t_1240.p());
                    let a_1241 = t_1240.live() as *const Message;
                    AssertHelper::ctor(
                        t_1242.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        809,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1242.live(), a_1241);
                }
            }
        }
        // No common ancestor.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refA(6), refNullA(2), module1).type".as_ptr(),
                c"kWasmArrayRef".as_ptr(),
                &Union(
                    refA(6, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmArrayRef_.p(),
            );
            let _gtest_ar_229 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1243, Message);
                    rt::temp!(t_1245, AssertHelper);
                    Message::ctor(t_1243.p());
                    let a_1244 = t_1243.live() as *const Message;
                    AssertHelper::ctor(
                        t_1245.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        811,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1245.live(), a_1244);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refA(6), refNullA(2), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refA(6, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_230 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1246, Message);
                    rt::temp!(t_1248, AssertHelper);
                    Message::ctor(t_1246.p());
                    let a_1247 = t_1246.live() as *const Message;
                    AssertHelper::ctor(
                        t_1248.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1248.live(), a_1247);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refS(0), refS(17), module1).type".as_ptr(),
                c"kWasmStructRef.AsNonNull()".as_ptr(),
                &Union(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &kWasmStructRef.AsNonNull(),
            );
            let _gtest_ar_231 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1249, Message);
                    rt::temp!(t_1251, AssertHelper);
                    Message::ctor(t_1249.p());
                    let a_1250 = t_1249.live() as *const Message;
                    AssertHelper::ctor(
                        t_1251.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1251.live(), a_1250);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refS(0), refS(17), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refS(17, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_232 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1252, Message);
                    rt::temp!(t_1254, AssertHelper);
                    Message::ctor(t_1252.p());
                    let a_1253 = t_1252.live() as *const Message;
                    AssertHelper::ctor(
                        t_1254.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1254.live(), a_1253);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(refF(10), refNullF(11), module1).type".as_ptr(),
                c"kWasmFuncRef".as_ptr(),
                &Union(
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmFuncRef_.p(),
            );
            let _gtest_ar_233 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1255, Message);
                    rt::temp!(t_1257, AssertHelper);
                    Message::ctor(t_1255.p());
                    let a_1256 = t_1255.live() as *const Message;
                    AssertHelper::ctor(
                        t_1257.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1257.live(), a_1256);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(refF(10), refNullF(11), module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(
                    refF(10, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refNullF(11, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_234 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1258, Message);
                    rt::temp!(t_1260, AssertHelper);
                    Message::ctor(t_1258.p());
                    let a_1259 = t_1258.live() as *const Message;
                    AssertHelper::ctor(
                        t_1260.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        816,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1260.live(), a_1259);
                }
            }
        }
        // Shared types
        let struct_shared = refS(40, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true));
        let function_shared = refF(41, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(struct_shared, struct_shared.AsNullable(), module1).type".as_ptr(),
                c"struct_shared.AsNullable()".as_ptr(),
                &Union(struct_shared, struct_shared.AsNullable(kNullable), module1).type_,
                &struct_shared.AsNullable(kNullable),
            );
            let _gtest_ar_235 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1261, Message);
                    rt::temp!(t_1263, AssertHelper);
                    Message::ctor(t_1261.p());
                    let a_1262 = t_1261.live() as *const Message;
                    AssertHelper::ctor(
                        t_1263.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        821,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1263.live(), a_1262);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(struct_shared, struct_type, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(struct_shared, struct_type, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_236 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1264, Message);
                    rt::temp!(t_1266, AssertHelper);
                    Message::ctor(t_1264.p());
                    let a_1265 = t_1264.live() as *const Message;
                    AssertHelper::ctor(
                        t_1266.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        822,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1266.live(), a_1265);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(struct_shared, function_shared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(struct_shared, function_shared, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_237 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1267, Message);
                    rt::temp!(t_1269, AssertHelper);
                    Message::ctor(t_1267.p());
                    let a_1268 = t_1267.live() as *const Message;
                    AssertHelper::ctor(
                        t_1269.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1269.live(), a_1268);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefI31Shared, module1).type".as_ptr(),
                c"struct_shared.AsCanBeI31()".as_ptr(),
                &Union(struct_shared, kRefI31Shared, module1).type_,
                &struct_shared.AsCanBeI31(true),
            );
            let _gtest_ar_238 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1270, Message);
                    rt::temp!(t_1272, AssertHelper);
                    Message::ctor(t_1270.p());
                    let a_1271 = t_1270.live() as *const Message;
                    AssertHelper::ctor(
                        t_1272.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        824,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1272.live(), a_1271);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefAnyShared, module1).type".as_ptr(),
                c"kRefAnyShared".as_ptr(),
                &Union(struct_shared, kRefAnyShared, module1).type_,
                &raw const kRefAnyShared,
            );
            let _gtest_ar_239 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1273, Message);
                    rt::temp!(t_1275, AssertHelper);
                    Message::ctor(t_1273.p());
                    let a_1274 = t_1273.live() as *const Message;
                    AssertHelper::ctor(
                        t_1275.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1275.live(), a_1274);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefNoneShared, module1).type".as_ptr(),
                c"struct_shared".as_ptr(),
                &Union(struct_shared, kRefNoneShared, module1).type_,
                &raw const struct_shared,
            );
            let _gtest_ar_240 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1276, Message);
                    rt::temp!(t_1278, AssertHelper);
                    Message::ctor(t_1276.p());
                    let a_1277 = t_1276.live() as *const Message;
                    AssertHelper::ctor(
                        t_1278.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        826,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1278.live(), a_1277);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(struct_shared, kRefAny, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(struct_shared, kRefAny, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_241 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1279, Message);
                    rt::temp!(t_1281, AssertHelper);
                    Message::ctor(t_1279.p());
                    let a_1280 = t_1279.live() as *const Message;
                    AssertHelper::ctor(
                        t_1281.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1281.live(), a_1280);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, struct_shared.AsNullable(), module1).type".as_ptr(),
                c"struct_shared".as_ptr(),
                &Intersection(struct_shared, struct_shared.AsNullable(kNullable), module1).type_,
                &raw const struct_shared,
            );
            let _gtest_ar_242 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1282, Message);
                    rt::temp!(t_1284, AssertHelper);
                    Message::ctor(t_1282.p());
                    let a_1283 = t_1282.live() as *const Message;
                    AssertHelper::ctor(
                        t_1284.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        828,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1284.live(), a_1283);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, struct_type, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(struct_shared, struct_type, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_243 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1285, Message);
                    rt::temp!(t_1287, AssertHelper);
                    Message::ctor(t_1285.p());
                    let a_1286 = t_1285.live() as *const Message;
                    AssertHelper::ctor(
                        t_1287.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        829,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1287.live(), a_1286);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, function_shared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(struct_shared, function_shared, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_244 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1288, Message);
                    rt::temp!(t_1290, AssertHelper);
                    Message::ctor(t_1288.p());
                    let a_1289 = t_1288.live() as *const Message;
                    AssertHelper::ctor(
                        t_1290.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        830,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1290.live(), a_1289);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared.AsNullable(), kRefNullI31Shared, module1).type".as_ptr(),
                c"kRefNullNoneShared".as_ptr(),
                &Intersection(struct_shared.AsNullable(kNullable), kRefNullI31Shared, module1).type_,
                &raw const kRefNullNoneShared,
            );
            let _gtest_ar_245 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1291, Message);
                    rt::temp!(t_1293, AssertHelper);
                    Message::ctor(t_1291.p());
                    let a_1292 = t_1291.live() as *const Message;
                    AssertHelper::ctor(
                        t_1293.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        832,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1293.live(), a_1292);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, kRefAnyShared, module1).type".as_ptr(),
                c"struct_shared".as_ptr(),
                &Intersection(struct_shared, kRefAnyShared, module1).type_,
                &raw const struct_shared,
            );
            let _gtest_ar_246 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1294, Message);
                    rt::temp!(t_1296, AssertHelper);
                    Message::ctor(t_1294.p());
                    let a_1295 = t_1294.live() as *const Message;
                    AssertHelper::ctor(
                        t_1296.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1296.live(), a_1295);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared.AsNullable(), kRefNullNoneShared, module1).type".as_ptr(),
                c"kRefNullNoneShared".as_ptr(),
                &Intersection(struct_shared.AsNullable(kNullable), kRefNullNoneShared, module1).type_,
                &raw const kRefNullNoneShared,
            );
            let _gtest_ar_247 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1297, Message);
                    rt::temp!(t_1299, AssertHelper);
                    Message::ctor(t_1297.p());
                    let a_1298 = t_1297.live() as *const Message;
                    AssertHelper::ctor(
                        t_1299.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        835,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1299.live(), a_1298);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(struct_shared, kRefAny, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(struct_shared, kRefAny, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_248 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1300, Message);
                    rt::temp!(t_1302, AssertHelper);
                    Message::ctor(t_1300.p());
                    let a_1301 = t_1300.live() as *const Message;
                    AssertHelper::ctor(
                        t_1302.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        836,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1302.live(), a_1301);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefFuncShared, module1).type".as_ptr(),
                c"kRefFuncShared".as_ptr(),
                &Union(function_shared, kRefFuncShared, module1).type_,
                &raw const kRefFuncShared,
            );
            let _gtest_ar_249 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1303, Message);
                    rt::temp!(t_1305, AssertHelper);
                    Message::ctor(t_1303.p());
                    let a_1304 = t_1303.live() as *const Message;
                    AssertHelper::ctor(
                        t_1305.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        837,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1305.live(), a_1304);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefFunc, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(function_shared, kRefFunc, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_250 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1306, Message);
                    rt::temp!(t_1308, AssertHelper);
                    Message::ctor(t_1306.p());
                    let a_1307 = t_1306.live() as *const Message;
                    AssertHelper::ctor(
                        t_1308.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        838,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1308.live(), a_1307);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefEqShared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(function_shared, kRefEqShared, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_251 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1309, Message);
                    rt::temp!(t_1311, AssertHelper);
                    Message::ctor(t_1309.p());
                    let a_1310 = t_1309.live() as *const Message;
                    AssertHelper::ctor(
                        t_1311.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        839,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1311.live(), a_1310);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefNoFuncShared, module1).type".as_ptr(),
                c"function_shared".as_ptr(),
                &Union(function_shared, kRefNoFuncShared, module1).type_,
                &raw const function_shared,
            );
            let _gtest_ar_252 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1312, Message);
                    rt::temp!(t_1314, AssertHelper);
                    Message::ctor(t_1312.p());
                    let a_1313 = t_1312.live() as *const Message;
                    AssertHelper::ctor(
                        t_1314.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        840,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1314.live(), a_1313);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(function_shared, kRefNoExternShared, module1).type".as_ptr(),
                c"kWasmTop".as_ptr(),
                &Union(function_shared, kRefNoExternShared, module1).type_,
                kWasmTop_.p(),
            );
            let _gtest_ar_253 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1315, Message);
                    rt::temp!(t_1317, AssertHelper);
                    Message::ctor(t_1315.p());
                    let a_1316 = t_1315.live() as *const Message;
                    AssertHelper::ctor(
                        t_1317.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        841,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1317.live(), a_1316);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefFuncShared, module1).type".as_ptr(),
                c"function_shared".as_ptr(),
                &Intersection(function_shared, kRefFuncShared, module1).type_,
                &raw const function_shared,
            );
            let _gtest_ar_254 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1318, Message);
                    rt::temp!(t_1320, AssertHelper);
                    Message::ctor(t_1318.p());
                    let a_1319 = t_1318.live() as *const Message;
                    AssertHelper::ctor(
                        t_1320.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        842,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1320.live(), a_1319);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefFunc, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(function_shared, kRefFunc, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_255 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1321, Message);
                    rt::temp!(t_1323, AssertHelper);
                    Message::ctor(t_1321.p());
                    let a_1322 = t_1321.live() as *const Message;
                    AssertHelper::ctor(
                        t_1323.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        843,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1323.live(), a_1322);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefEqShared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(function_shared, kRefEqShared, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_256 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1324, Message);
                    rt::temp!(t_1326, AssertHelper);
                    Message::ctor(t_1324.p());
                    let a_1325 = t_1324.live() as *const Message;
                    AssertHelper::ctor(
                        t_1326.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1326.live(), a_1325);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(function_shared.AsNullable(), kRefNullNoFuncShared, module1).type".as_ptr(),
                c"kRefNullNoFuncShared".as_ptr(),
                &Intersection(function_shared.AsNullable(kNullable), kRefNullNoFuncShared, module1).type_,
                &raw const kRefNullNoFuncShared,
            );
            let _gtest_ar_257 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1327, Message);
                    rt::temp!(t_1329, AssertHelper);
                    Message::ctor(t_1327.p());
                    let a_1328 = t_1327.live() as *const Message;
                    AssertHelper::ctor(
                        t_1329.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1329.live(), a_1328);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(function_shared, kRefNoExternShared, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(function_shared, kRefNoExternShared, module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_258 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1330, Message);
                    rt::temp!(t_1332, AssertHelper);
                    Message::ctor(t_1330.p());
                    let a_1331 = t_1330.live() as *const Message;
                    AssertHelper::ctor(
                        t_1332.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        847,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1332.live(), a_1331);
                }
            }
        }
        // Orthogonal can_be_i31 tests.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmI31Ref.base.base.can_be_i31()),
                expected_result: true,
            };
            let _gtest_are__139 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1333, Message);
                    rt::temp!(t_1336, basic_string<i8>);
                    rt::temp!(t_1335, AssertHelper);
                    Message::ctor(t_1333.p());
                    let a_1334 = t_1333.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1335.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        851,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1336.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmI31Ref.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1336.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1335.live(), a_1334);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmI31Ref.base.base.is_nullable()),
                expected_result: true,
            };
            let _gtest_are__140 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1337, Message);
                    rt::temp!(t_1340, basic_string<i8>);
                    rt::temp!(t_1339, AssertHelper);
                    Message::ctor(t_1337.p());
                    let a_1338 = t_1337.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1339.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        852,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1340.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmI31Ref.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1340.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1339.live(), a_1338);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_GenericKind_GenericKind(
                &raw mut gtest_ar,
                c"kWasmI31Ref.generic_kind()".as_ptr(),
                c"GenericKind::kI31".as_ptr(),
                &kWasmI31Ref.base.base.generic_kind(),
                &generic_kind::kI31,
            );
            let _gtest_ar_259 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1341, Message);
                    rt::temp!(t_1343, AssertHelper);
                    Message::ctor(t_1341.p());
                    let a_1342 = t_1341.live() as *const Message;
                    AssertHelper::ctor(
                        t_1343.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        853,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1343.live(), a_1342);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1344, basic_string<i8>);
                EqHelper::Compare_string_ref::<7>(
                    &raw mut gtest_ar,
                    c"kWasmI31Ref.name()".as_ptr(),
                    c"\"i31ref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1344.p(), &raw const (*kWasmI31Ref_.p()).base.base);
                        t_1344.live()
                    },
                    c"i31ref".as_ptr() as *const [i8; 7],
                );
            }
            let _gtest_ar_260 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1345, Message);
                    rt::temp!(t_1347, AssertHelper);
                    Message::ctor(t_1345.p());
                    let a_1346 = t_1345.live() as *const Message;
                    AssertHelper::ctor(
                        t_1347.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1347.live(), a_1346);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmI31Ref.base.base.is_uninhabited()),
                expected_result: false,
            };
            let _gtest_are__141 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1348, Message);
                    rt::temp!(t_1351, basic_string<i8>);
                    rt::temp!(t_1350, AssertHelper);
                    Message::ctor(t_1348.p());
                    let a_1349 = t_1348.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1350.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        855,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1351.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmI31Ref.is_uninhabited()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1351.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1350.live(), a_1349);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmRefI31.base.base.can_be_i31()),
                expected_result: true,
            };
            let _gtest_are__142 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1352, Message);
                    rt::temp!(t_1355, basic_string<i8>);
                    rt::temp!(t_1354, AssertHelper);
                    Message::ctor(t_1352.p());
                    let a_1353 = t_1352.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1354.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        857,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1355.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefI31.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1355.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1354.live(), a_1353);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmRefI31.base.base.is_nullable()),
                expected_result: false,
            };
            let _gtest_are__143 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1356, Message);
                    rt::temp!(t_1359, basic_string<i8>);
                    rt::temp!(t_1358, AssertHelper);
                    Message::ctor(t_1356.p());
                    let a_1357 = t_1356.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1358.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        858,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1359.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefI31.is_nullable()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1359.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1358.live(), a_1357);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_GenericKind_GenericKind(
                &raw mut gtest_ar,
                c"kWasmRefI31.generic_kind()".as_ptr(),
                c"GenericKind::kI31".as_ptr(),
                &kWasmRefI31.base.base.generic_kind(),
                &generic_kind::kI31,
            );
            let _gtest_ar_261 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1360, Message);
                    rt::temp!(t_1362, AssertHelper);
                    Message::ctor(t_1360.p());
                    let a_1361 = t_1360.live() as *const Message;
                    AssertHelper::ctor(
                        t_1362.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        859,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1362.live(), a_1361);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1363, basic_string<i8>);
                EqHelper::Compare_string_ref::<10>(
                    &raw mut gtest_ar,
                    c"kWasmRefI31.name()".as_ptr(),
                    c"\"(ref i31)\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1363.p(), &raw const (*kWasmRefI31_.p()).base.base);
                        t_1363.live()
                    },
                    c"(ref i31)".as_ptr() as *const [i8; 10],
                );
            }
            let _gtest_ar_262 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1364, Message);
                    rt::temp!(t_1366, AssertHelper);
                    Message::ctor(t_1364.p());
                    let a_1365 = t_1364.live() as *const Message;
                    AssertHelper::ctor(
                        t_1366.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        860,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1366.live(), a_1365);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmRefI31.base.base.is_uninhabited()),
                expected_result: false,
            };
            let _gtest_are__144 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1367, Message);
                    rt::temp!(t_1370, basic_string<i8>);
                    rt::temp!(t_1369, AssertHelper);
                    Message::ctor(t_1367.p());
                    let a_1368 = t_1367.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1369.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        861,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1370.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefI31.is_uninhabited()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1370.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1369.live(), a_1368);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmEqRef.base.base.can_be_i31()),
                expected_result: true,
            };
            let _gtest_are__145 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1371, Message);
                    rt::temp!(t_1374, basic_string<i8>);
                    rt::temp!(t_1373, AssertHelper);
                    Message::ctor(t_1371.p());
                    let a_1372 = t_1371.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1373.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        863,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1374.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmEqRef.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1374.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1373.live(), a_1372);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmEqRef.base.base.is_nullable()),
                expected_result: true,
            };
            let _gtest_are__146 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1375, Message);
                    rt::temp!(t_1378, basic_string<i8>);
                    rt::temp!(t_1377, AssertHelper);
                    Message::ctor(t_1375.p());
                    let a_1376 = t_1375.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1377.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        864,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1378.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmEqRef.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1378.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1377.live(), a_1376);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_GenericKind_GenericKind(
                &raw mut gtest_ar,
                c"kWasmEqRef.generic_kind()".as_ptr(),
                c"GenericKind::kEq".as_ptr(),
                &kWasmEqRef.base.base.generic_kind(),
                &generic_kind::kEq,
            );
            let _gtest_ar_263 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1379, Message);
                    rt::temp!(t_1381, AssertHelper);
                    Message::ctor(t_1379.p());
                    let a_1380 = t_1379.live() as *const Message;
                    AssertHelper::ctor(
                        t_1381.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        865,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1381.live(), a_1380);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1382, basic_string<i8>);
                EqHelper::Compare_string_ref::<6>(
                    &raw mut gtest_ar,
                    c"kWasmEqRef.name()".as_ptr(),
                    c"\"eqref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1382.p(), &raw const (*kWasmEqRef_.p()).base.base);
                        t_1382.live()
                    },
                    c"eqref".as_ptr() as *const [i8; 6],
                );
            }
            let _gtest_ar_264 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1383, Message);
                    rt::temp!(t_1385, AssertHelper);
                    Message::ctor(t_1383.p());
                    let a_1384 = t_1383.live() as *const Message;
                    AssertHelper::ctor(
                        t_1385.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        866,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1385.live(), a_1384);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmAnyRef.base.base.can_be_i31()),
                expected_result: true,
            };
            let _gtest_are__147 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1386, Message);
                    rt::temp!(t_1389, basic_string<i8>);
                    rt::temp!(t_1388, AssertHelper);
                    Message::ctor(t_1386.p());
                    let a_1387 = t_1386.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1388.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        868,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1389.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmAnyRef.can_be_i31()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1389.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1388.live(), a_1387);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmAnyRef.base.base.is_nullable()),
                expected_result: true,
            };
            let _gtest_are__148 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1390, Message);
                    rt::temp!(t_1393, basic_string<i8>);
                    rt::temp!(t_1392, AssertHelper);
                    Message::ctor(t_1390.p());
                    let a_1391 = t_1390.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1392.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        869,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1393.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmAnyRef.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1393.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1392.live(), a_1391);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_GenericKind_GenericKind(
                &raw mut gtest_ar,
                c"kWasmAnyRef.generic_kind()".as_ptr(),
                c"GenericKind::kAny".as_ptr(),
                &kWasmAnyRef.base.base.generic_kind(),
                &generic_kind::kAny,
            );
            let _gtest_ar_265 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1394, Message);
                    rt::temp!(t_1396, AssertHelper);
                    Message::ctor(t_1394.p());
                    let a_1395 = t_1394.live() as *const Message;
                    AssertHelper::ctor(
                        t_1396.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1396.live(), a_1395);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1397, basic_string<i8>);
                EqHelper::Compare_string_ref::<7>(
                    &raw mut gtest_ar,
                    c"kWasmAnyRef.name()".as_ptr(),
                    c"\"anyref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1397.p(), &raw const (*kWasmAnyRef_.p()).base.base);
                        t_1397.live()
                    },
                    c"anyref".as_ptr() as *const [i8; 7],
                );
            }
            let _gtest_ar_266 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1398, Message);
                    rt::temp!(t_1400, AssertHelper);
                    Message::ctor(t_1398.p());
                    let a_1399 = t_1398.live() as *const Message;
                    AssertHelper::ctor(
                        t_1400.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1400.live(), a_1399);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmNullRef.base.base.can_be_i31()),
                expected_result: false,
            };
            let _gtest_are__149 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1401, Message);
                    rt::temp!(t_1404, basic_string<i8>);
                    rt::temp!(t_1403, AssertHelper);
                    Message::ctor(t_1401.p());
                    let a_1402 = t_1401.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1403.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        873,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1404.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmNullRef.can_be_i31()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1404.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1403.live(), a_1402);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmNullRef.base.base.is_nullable()),
                expected_result: true,
            };
            let _gtest_are__150 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1405, Message);
                    rt::temp!(t_1408, basic_string<i8>);
                    rt::temp!(t_1407, AssertHelper);
                    Message::ctor(t_1405.p());
                    let a_1406 = t_1405.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1407.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        874,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1408.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmNullRef.is_nullable()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1408.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1407.live(), a_1406);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_GenericKind_GenericKind(
                &raw mut gtest_ar,
                c"kWasmNullRef.generic_kind()".as_ptr(),
                c"GenericKind::kNone".as_ptr(),
                &kWasmNullRef.base.base.generic_kind(),
                &generic_kind::kNone,
            );
            let _gtest_ar_267 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1409, Message);
                    rt::temp!(t_1411, AssertHelper);
                    Message::ctor(t_1409.p());
                    let a_1410 = t_1409.live() as *const Message;
                    AssertHelper::ctor(
                        t_1411.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        875,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1411.live(), a_1410);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1412, basic_string<i8>);
                EqHelper::Compare_string_ref::<8>(
                    &raw mut gtest_ar,
                    c"kWasmNullRef.name()".as_ptr(),
                    c"\"nullref\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1412.p(), &raw const (*kWasmNullRef_.p()).base.base);
                        t_1412.live()
                    },
                    c"nullref".as_ptr() as *const [i8; 8],
                );
            }
            let _gtest_ar_268 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1413, Message);
                    rt::temp!(t_1415, AssertHelper);
                    Message::ctor(t_1413.p());
                    let a_1414 = t_1413.live() as *const Message;
                    AssertHelper::ctor(
                        t_1415.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        876,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1415.live(), a_1414);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"ValueType{kWasmI31Ref.AsNonI31()}".as_ptr(),
                c"kWasmNullRef".as_ptr(),
                &ValueType { base: kWasmI31Ref.AsNonI31().base.base },
                kWasmNullRef_.p(),
            );
            let _gtest_ar_269 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1416, Message);
                    rt::temp!(t_1418, AssertHelper);
                    Message::ctor(t_1416.p());
                    let a_1417 = t_1416.live() as *const Message;
                    AssertHelper::ctor(
                        t_1418.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        877,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1418.live(), a_1417);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"ValueType{kWasmNullRef.AsCanBeI31()}".as_ptr(),
                c"kWasmI31Ref".as_ptr(),
                &ValueType { base: kWasmNullRef.AsCanBeI31(true).base.base },
                kWasmI31Ref_.p(),
            );
            let _gtest_ar_270 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1419, Message);
                    rt::temp!(t_1421, AssertHelper);
                    Message::ctor(t_1419.p());
                    let a_1420 = t_1419.live() as *const Message;
                    AssertHelper::ctor(
                        t_1421.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        878,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1421.live(), a_1420);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmRefNone.base.base.can_be_i31()),
                expected_result: false,
            };
            let _gtest_are__151 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1422, Message);
                    rt::temp!(t_1425, basic_string<i8>);
                    rt::temp!(t_1424, AssertHelper);
                    Message::ctor(t_1422.p());
                    let a_1423 = t_1422.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1424.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        880,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1425.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefNone.can_be_i31()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1425.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1424.live(), a_1423);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmRefNone.base.base.is_nullable()),
                expected_result: false,
            };
            let _gtest_are__152 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1426, Message);
                    rt::temp!(t_1429, basic_string<i8>);
                    rt::temp!(t_1428, AssertHelper);
                    Message::ctor(t_1426.p());
                    let a_1427 = t_1426.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1428.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        881,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1429.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefNone.is_nullable()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1429.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1428.live(), a_1427);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(kWasmRefNone.base.base.is_uninhabited()),
                expected_result: true,
            };
            let _gtest_are__153 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1430, Message);
                    rt::temp!(t_1433, basic_string<i8>);
                    rt::temp!(t_1432, AssertHelper);
                    Message::ctor(t_1430.p());
                    let a_1431 = t_1430.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1432.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        882,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1433.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kWasmRefNone.is_uninhabited()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1433.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1432.live(), a_1431);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"ValueType{kWasmRefI31.AsNonI31()}".as_ptr(),
                c"kWasmRefNone".as_ptr(),
                &ValueType { base: kWasmRefI31.AsNonI31().base.base },
                kWasmRefNone_.p(),
            );
            let _gtest_ar_271 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1434, Message);
                    rt::temp!(t_1436, AssertHelper);
                    Message::ctor(t_1434.p());
                    let a_1435 = t_1434.live() as *const Message;
                    AssertHelper::ctor(
                        t_1436.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        883,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1436.live(), a_1435);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"ValueType{kWasmRefNone.AsCanBeI31()}".as_ptr(),
                c"kWasmRefI31".as_ptr(),
                &ValueType { base: kWasmRefNone.AsCanBeI31(true).base.base },
                kWasmRefI31_.p(),
            );
            let _gtest_ar_272 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1437, Message);
                    rt::temp!(t_1439, AssertHelper);
                    Message::ctor(t_1437.p());
                    let a_1438 = t_1437.live() as *const Message;
                    AssertHelper::ctor(
                        t_1439.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        884,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1439.live(), a_1438);
                }
            }
        }
        // Finer-grained union/intersection cases with can_be_i31:
        let struct_or_i31 = refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsCanBeI31(true);
        let array_or_i31 = refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsCanBeI31(true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1440, basic_string<i8>);
                EqHelper::Compare_string_ref::<12>(
                    &raw mut gtest_ar,
                    c"struct_or_i31.name()".as_ptr(),
                    c"\"(ref 0)|i31\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1440.p(), &raw const struct_or_i31.base);
                        t_1440.live()
                    },
                    c"(ref 0)|i31".as_ptr() as *const [i8; 12],
                );
            }
            let _gtest_ar_273 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1441, Message);
                    rt::temp!(t_1443, AssertHelper);
                    Message::ctor(t_1441.p());
                    let a_1442 = t_1441.live() as *const Message;
                    AssertHelper::ctor(
                        t_1443.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        889,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1443.live(), a_1442);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refS(0), kWasmRefI31, module1).type".as_ptr(),
                c"struct_or_i31".as_ptr(),
                &Union(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    kWasmRefI31.base.to_ValueType(),
                    module1,
                )
                .type_,
                &raw const struct_or_i31,
            );
            let _gtest_ar_274 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1444, Message);
                    rt::temp!(t_1446, AssertHelper);
                    Message::ctor(t_1444.p());
                    let a_1445 = t_1444.live() as *const Message;
                    AssertHelper::ctor(
                        t_1446.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        890,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1446.live(), a_1445);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refS(0).AsExact(), kWasmRefI31, module1).type".as_ptr(),
                c"refS(0).AsExact().AsCanBeI31()".as_ptr(),
                &Union(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact),
                    kWasmRefI31.base.to_ValueType(),
                    module1,
                )
                .type_,
                &refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact).AsCanBeI31(true),
            );
            let _gtest_ar_275 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1447, Message);
                    rt::temp!(t_1449, AssertHelper);
                    Message::ctor(t_1447.p());
                    let a_1448 = t_1447.live() as *const Message;
                    AssertHelper::ctor(
                        t_1449.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        891,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1449.live(), a_1448);
                }
            }
        }
        // Union of struct and array is eq WITHOUT i31:
        let eq_no_i31 = kWasmEqRef.AsNonNull().AsNonI31().base.to_ValueType();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1450, basic_string<i8>);
                EqHelper::Compare_string_ref::<15>(
                    &raw mut gtest_ar,
                    c"eq_no_i31.name()".as_ptr(),
                    c"\"(ref eq)∖i31\"".as_ptr(),
                    {
                        ValueTypeBase::name(t_1450.p(), &raw const eq_no_i31.base);
                        t_1450.live()
                    },
                    c"(ref eq)∖i31".as_ptr() as *const [i8; 15],
                );
            }
            let _gtest_ar_276 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1451, Message);
                    rt::temp!(t_1453, AssertHelper);
                    Message::ctor(t_1451.p());
                    let a_1452 = t_1451.live() as *const Message;
                    AssertHelper::ctor(
                        t_1453.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        895,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1453.live(), a_1452);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(refS(0), refA(2), module1).type".as_ptr(),
                c"eq_no_i31".as_ptr(),
                &Union(
                    refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                    module1,
                )
                .type_,
                &raw const eq_no_i31,
            );
            let _gtest_ar_277 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1454, Message);
                    rt::temp!(t_1456, AssertHelper);
                    Message::ctor(t_1454.p());
                    let a_1455 = t_1454.live() as *const Message;
                    AssertHelper::ctor(
                        t_1456.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        896,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1456.live(), a_1455);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(eq_no_i31.base.can_be_i31()),
                expected_result: false,
            };
            let _gtest_are__154 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1457, Message);
                    rt::temp!(t_1460, basic_string<i8>);
                    rt::temp!(t_1459, AssertHelper);
                    Message::ctor(t_1457.p());
                    let a_1458 = t_1457.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1459.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        897,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1460.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eq_no_i31.can_be_i31()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1460.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1459.live(), a_1458);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapTypesUnrelated(
                    eq_no_i31.heap_type(),
                    kWasmRefI31.heap_type(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__155 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1461, Message);
                    rt::temp!(t_1464, basic_string<i8>);
                    rt::temp!(t_1463, AssertHelper);
                    Message::ctor(t_1461.p());
                    let a_1462 = t_1461.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1463.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        899,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1464.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapTypesUnrelated(eq_no_i31.heap_type(), kWasmRefI31.heap_type(), module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1464.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1463.live(), a_1462);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(eq_no_i31, kWasmRefI31, module1).type".as_ptr(),
                c"kWasmBottom".as_ptr(),
                &Intersection(eq_no_i31, kWasmRefI31.base.to_ValueType(), module1).type_,
                kWasmBottom_.p(),
            );
            let _gtest_ar_278 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1465, Message);
                    rt::temp!(t_1467, AssertHelper);
                    Message::ctor(t_1465.p());
                    let a_1466 = t_1465.live() as *const Message;
                    AssertHelper::ctor(
                        t_1467.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        900,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1467.live(), a_1466);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Union(eq_no_i31, kWasmRefI31, module1).type".as_ptr(),
                c"kWasmEqRef.AsNonNull()".as_ptr(),
                &Union(eq_no_i31, kWasmRefI31.base.to_ValueType(), module1).type_,
                &kWasmEqRef.AsNonNull(),
            );
            let _gtest_ar_279 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1468, Message);
                    rt::temp!(t_1470, AssertHelper);
                    Message::ctor(t_1468.p());
                    let a_1469 = t_1468.live() as *const Message;
                    AssertHelper::ctor(
                        t_1470.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        901,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1470.live(), a_1469);
                }
            }
        }
        // Intersection of ($s0 | i31) and ($a2 | i31) is i31:
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_IndependentHeapType(
                &raw mut gtest_ar,
                c"Intersection(struct_or_i31, array_or_i31, module1).type".as_ptr(),
                c"kWasmRefI31".as_ptr(),
                &Intersection(struct_or_i31, array_or_i31, module1).type_,
                kWasmRefI31_.p(),
            );
            let _gtest_ar_280 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1471, Message);
                    rt::temp!(t_1473, AssertHelper);
                    Message::ctor(t_1471.p());
                    let a_1472 = t_1471.live() as *const Message;
                    AssertHelper::ctor(
                        t_1473.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        904,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1473.live(), a_1472);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapTypesUnrelated(
                    struct_or_i31.heap_type(),
                    array_or_i31.heap_type(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__156 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1474, Message);
                    rt::temp!(t_1477, basic_string<i8>);
                    rt::temp!(t_1476, AssertHelper);
                    Message::ctor(t_1474.p());
                    let a_1475 = t_1474.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1476.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        906,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1477.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapTypesUnrelated(struct_or_i31.heap_type(), array_or_i31.heap_type(), module1)"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1477.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1476.live(), a_1475);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapTypesUnrelated(
                    struct_or_i31.AsNonI31().heap_type(),
                    array_or_i31.AsNonI31().heap_type(),
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__157 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1478, Message);
                    rt::temp!(t_1481, basic_string<i8>);
                    rt::temp!(t_1480, AssertHelper);
                    Message::ctor(t_1478.p());
                    let a_1479 = t_1478.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1480.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        909,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_1481.p(), &raw const gtest_are_.assertion_result, c"HeapTypesUnrelated(struct_or_i31.AsNonI31().heap_type(), array_or_i31.AsNonI31().heap_type(), module1)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_1481.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1480.live(), a_1479);
                }
            }
        }
        // Subtyping and intersection with struct hierarchy ($1 <: $0):
        let s0 = refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        let s1 = refS(1, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
        let s0_i31 = s0.AsCanBeI31(true);
        let s1_i31 = s1.AsCanBeI31(true);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    s0, s0_i31, module1,
                )),
                expected_result: true,
            };
            let _gtest_are__158 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1482, Message);
                    rt::temp!(t_1485, basic_string<i8>);
                    rt::temp!(t_1484, AssertHelper);
                    Message::ctor(t_1482.p());
                    let a_1483 = t_1482.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1484.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1485.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s0_i31, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1485.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1484.live(), a_1483);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(s0, s0_i31, module1, module2),
                ),
                expected_result: true,
            };
            let _gtest_are__159 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1486, Message);
                    rt::temp!(t_1489, basic_string<i8>);
                    rt::temp!(t_1488, AssertHelper);
                    Message::ctor(t_1486.p());
                    let a_1487 = t_1486.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1488.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1489.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s0_i31, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1489.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1488.live(), a_1487);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    kWasmRefI31.base.to_ValueType(),
                    s0_i31,
                    module1,
                )),
                expected_result: true,
            };
            let _gtest_are__160 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1490, Message);
                    rt::temp!(t_1493, basic_string<i8>);
                    rt::temp!(t_1492, AssertHelper);
                    Message::ctor(t_1490.p());
                    let a_1491 = t_1490.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1492.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        917,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1493.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kWasmRefI31, s0_i31, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1493.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1492.live(), a_1491);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                        kWasmRefI31.base.to_ValueType(),
                        s0_i31,
                        module1,
                        module2,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__161 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1494, Message);
                    rt::temp!(t_1497, basic_string<i8>);
                    rt::temp!(t_1496, AssertHelper);
                    Message::ctor(t_1494.p());
                    let a_1495 = t_1494.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1496.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        917,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1497.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(kWasmRefI31, s0_i31, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1497.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1496.live(), a_1495);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    s1_i31, s0_i31, module1,
                )),
                expected_result: true,
            };
            let _gtest_are__162 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1498, Message);
                    rt::temp!(t_1501, basic_string<i8>);
                    rt::temp!(t_1500, AssertHelper);
                    Message::ctor(t_1498.p());
                    let a_1499 = t_1498.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1500.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        918,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1501.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0_i31, module1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1501.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1500.live(), a_1499);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(s1_i31, s0_i31, module1, module2),
                ),
                expected_result: true,
            };
            let _gtest_are__163 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1502, Message);
                    rt::temp!(t_1505, basic_string<i8>);
                    rt::temp!(t_1504, AssertHelper);
                    Message::ctor(t_1502.p());
                    let a_1503 = t_1502.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1504.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        918,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1505.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0_i31, module1, module2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_1505.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1504.live(), a_1503);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    s1_i31, s0, module1,
                )),
                expected_result: false,
            };
            let _gtest_are__164 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1506, Message);
                    rt::temp!(t_1509, basic_string<i8>);
                    rt::temp!(t_1508, AssertHelper);
                    Message::ctor(t_1506.p());
                    let a_1507 = t_1506.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1508.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1509.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1509.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1508.live(), a_1507);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(s1_i31, s0, module1, module2),
                ),
                expected_result: false,
            };
            let _gtest_are__165 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1510, Message);
                    rt::temp!(t_1513, basic_string<i8>);
                    rt::temp!(t_1512, AssertHelper);
                    Message::ctor(t_1510.p());
                    let a_1511 = t_1510.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1512.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1513.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s1_i31, s0, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1513.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1512.live(), a_1511);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                    s0, s1_i31, module1,
                )),
                expected_result: false,
            };
            let _gtest_are__166 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1514, Message);
                    rt::temp!(t_1517, basic_string<i8>);
                    rt::temp!(t_1516, AssertHelper);
                    Message::ctor(t_1514.p());
                    let a_1515 = t_1514.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1516.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1517.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s1_i31, module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1517.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1516.live(), a_1515);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(s0, s1_i31, module1, module2),
                ),
                expected_result: false,
            };
            let _gtest_are__167 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1518, Message);
                    rt::temp!(t_1521, basic_string<i8>);
                    rt::temp!(t_1520, AssertHelper);
                    Message::ctor(t_1518.p());
                    let a_1519 = t_1518.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1520.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1521.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsSubtypeOf(s0, s1_i31, module1, module2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1521.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1520.live(), a_1519);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapTypesUnrelated(
                    s1_i31.heap_type(),
                    s0.heap_type(),
                    module1,
                )),
                expected_result: false,
            };
            let _gtest_are__168 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1522, Message);
                    rt::temp!(t_1525, basic_string<i8>);
                    rt::temp!(t_1524, AssertHelper);
                    Message::ctor(t_1522.p());
                    let a_1523 = t_1522.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_1524.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        922,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_1525.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapTypesUnrelated(s1_i31.heap_type(), s0.heap_type(), module1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_1525.live()
                        }),
                    );
                    AssertHelper::op_assign(t_1524.live(), a_1523);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Intersection(s1_i31, s0, module1).type".as_ptr(),
                c"s1".as_ptr(),
                &Intersection(s1_i31, s0, module1).type_,
                &raw const s1,
            );
            let _gtest_ar_281 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1526, Message);
                    rt::temp!(t_1528, AssertHelper);
                    Message::ctor(t_1526.p());
                    let a_1527 = t_1526.live() as *const Message;
                    AssertHelper::ctor(
                        t_1528.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        923,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1528.live(), a_1527);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ValueType_ValueType(
                &raw mut gtest_ar,
                c"Union(s1_i31, s0, module1).type".as_ptr(),
                c"s0_i31".as_ptr(),
                &Union(s1_i31, s0, module1).type_,
                &raw const s0_i31,
            );
            let _gtest_ar_282 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1529, Message);
                    rt::temp!(t_1531, AssertHelper);
                    Message::ctor(t_1529.p());
                    let a_1530 = t_1529.live() as *const Message;
                    AssertHelper::ctor(
                        t_1531.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        924,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_1531.live(), a_1530);
                }
            }
        }
        // Generic test covering all kinds of always applicable rules (like
        // commutativity).
        let mut test_types = vector_ValueType::new();
        let _test_types = rt::guard(&raw mut test_types);
        vector_ValueType::__Cr_reserve_usize_4df19(
            &raw mut test_types,
            rt::len(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p())
                + rt::len(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p())
                + 20,
        );
        vector_ValueType::__Cr_insert_T_T_T_542_8ec91(
            &raw mut test_types,
            __wrap_iter::<*const ValueType>::new_T_56(vector_ValueType::end(&raw mut test_types)),
            __Cr_begin_T_23_2e67b::<ValueType, 7>(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()),
            __Cr_end_T_28_45b61::<ValueType, 7>(WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types.p()),
        );
        vector_ValueType::__Cr_insert_T_T_T_542_8ec91(
            &raw mut test_types,
            __wrap_iter::<*const ValueType>::new_T_56(vector_ValueType::end(&raw mut test_types)),
            __Cr_begin_T_23_2e67b::<ValueType, 35>(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()),
            __Cr_end_T_28_45b61::<ValueType, 35>(WasmSubtypingTest_Subtyping_Test_TestBody_ref_types.p()),
        );
        vector_ValueType::__Cr_push_back_T_780bf(&raw mut test_types, kWasmBottom.base.to_ValueType());
        vector_ValueType::__Cr_push_back_T_780bf(&raw mut test_types, kWasmTop.base.to_ValueType());
        {
            rt::local!(t_1532, [ValueType; 14]);
            *(t_1532 as *mut ValueType) = refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
            *(t_1532 as *mut ValueType).add(1) = refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
            *(t_1532 as *mut ValueType).add(2) =
                refNullS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact);
            *(t_1532 as *mut ValueType).add(3) =
                refS(0, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact);
            *(t_1532 as *mut ValueType).add(4) =
                refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
            *(t_1532 as *mut ValueType).add(5) = refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
            *(t_1532 as *mut ValueType).add(6) =
                refNullA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact);
            *(t_1532 as *mut ValueType).add(7) =
                refA(2, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)).AsExact(kExact);
            *(t_1532 as *mut ValueType).add(8) = kWasmStructRef.base.to_ValueType();
            *(t_1532 as *mut ValueType).add(9) = kWasmStructRef.AsNonNull().base.to_ValueType();
            *(t_1532 as *mut ValueType).add(10) = kWasmArrayRef.base.to_ValueType();
            *(t_1532 as *mut ValueType).add(11) = kWasmArrayRef.AsNonNull().base.to_ValueType();
            *(t_1532 as *mut ValueType).add(12) = kWasmStringRef.base.to_ValueType();
            *(t_1532 as *mut ValueType).add(13) = kWasmRefString.base.to_ValueType();
            let range_15 = initializer_list::<ValueType> { __begin_: t_1532 as *const ValueType, __size_: 14 };
            for base in rt::values(range_15.begin(), range_15.end()) {
                vector_ValueType::__Cr_push_back_T_780bf(&raw mut test_types, base.AsCanBeI31(true));
            }
        }
        {
            let mut t_1533 = rt::room!([ValueType; 4]);
            *(&raw mut t_1533 as *mut ValueType) = kWasmEqRef.base.to_ValueType();
            *(&raw mut t_1533 as *mut ValueType).add(1) = kWasmEqRef.AsNonNull().base.to_ValueType();
            *(&raw mut t_1533 as *mut ValueType).add(2) = kWasmAnyRef.base.to_ValueType();
            *(&raw mut t_1533 as *mut ValueType).add(3) = kWasmAnyRef.AsNonNull().base.to_ValueType();
            let range_16 = initializer_list::<ValueType> { __begin_: &raw mut t_1533 as *const ValueType, __size_: 4 };
            for base in rt::values(range_16.begin(), range_16.end()) {
                vector_ValueType::__Cr_push_back_T_780bf(&raw mut test_types, base.AsNonI31());
            }
        }
        for type_a in rt::values(
            vector_ValueType::begin(&raw mut test_types).__i_,
            vector_ValueType::end(&raw mut test_types).__i_,
        ) {
            rt::local!(gtest_trace_951, ScopedTrace);
            {
                rt::temp!(t_1535, basic_string<i8>);
                rt::temp!(t_1534, basic_string<i8>);
                ScopedTrace::ctor_string_ref(
                    gtest_trace_951,
                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                    951,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_1534.p(), c"a = ".as_ptr(), {
                            ValueTypeBase::name(t_1535.p(), &raw const type_a.base);
                            t_1535.live()
                        });
                        t_1534.live()
                    },
                );
            }
            let _gtest_trace_951 = rt::guard(gtest_trace_951);
            // Neutral elements: kWasmTop wrt. intersection, kWasmBottom wrt. union.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_ValueType_ValueType(
                    &raw mut gtest_ar,
                    c"Intersection(type_a, kWasmTop, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &Intersection(type_a, kWasmTop.base.to_ValueType(), module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar_283 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1536, Message);
                        rt::temp!(t_1538, AssertHelper);
                        Message::ctor(t_1536.p());
                        let a_1537 = t_1536.live() as *const Message;
                        AssertHelper::ctor(
                            t_1538.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            953,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_1538.live(), a_1537);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_ValueType_ValueType(
                    &raw mut gtest_ar,
                    c"Union(type_a, kWasmBottom, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &Union(type_a, kWasmBottom.base.to_ValueType(), module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar_284 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1539, Message);
                        rt::temp!(t_1541, AssertHelper);
                        Message::ctor(t_1539.p());
                        let a_1540 = t_1539.live() as *const Message;
                        AssertHelper::ctor(
                            t_1541.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            954,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_1541.live(), a_1540);
                    }
                }
            }
            // Absorbing element: kWasmTop wrt. union, kWasmBottom wrt. intersection.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_ValueType_IndependentHeapType(
                    &raw mut gtest_ar,
                    c"Union(type_a, kWasmTop, module1).type".as_ptr(),
                    c"kWasmTop".as_ptr(),
                    &Union(type_a, kWasmTop.base.to_ValueType(), module1).type_,
                    kWasmTop_.p(),
                );
                let _gtest_ar_285 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1542, Message);
                        rt::temp!(t_1544, AssertHelper);
                        Message::ctor(t_1542.p());
                        let a_1543 = t_1542.live() as *const Message;
                        AssertHelper::ctor(
                            t_1544.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            956,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_1544.live(), a_1543);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_ValueType_IndependentHeapType(
                    &raw mut gtest_ar,
                    c"Intersection(type_a, kWasmBottom, module1).type".as_ptr(),
                    c"kWasmBottom".as_ptr(),
                    &Intersection(type_a, kWasmBottom.base.to_ValueType(), module1).type_,
                    kWasmBottom_.p(),
                );
                let _gtest_ar_286 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1545, Message);
                        rt::temp!(t_1547, AssertHelper);
                        Message::ctor(t_1545.p());
                        let a_1546 = t_1545.live() as *const Message;
                        AssertHelper::ctor(
                            t_1547.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            957,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_1547.live(), a_1546);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_ValueType_ValueType(
                    &raw mut gtest_ar,
                    c"Union(type_a, type_a, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &Union(type_a, type_a, module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar_287 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1548, Message);
                        rt::temp!(t_1550, AssertHelper);
                        Message::ctor(t_1548.p());
                        let a_1549 = t_1548.live() as *const Message;
                        AssertHelper::ctor(
                            t_1550.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            959,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_1550.live(), a_1549);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_ValueType_ValueType(
                    &raw mut gtest_ar,
                    c"Intersection(type_a, type_a, module1).type".as_ptr(),
                    c"type_a".as_ptr(),
                    &Intersection(type_a, type_a, module1).type_,
                    &raw const type_a,
                );
                let _gtest_ar_288 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1551, Message);
                        rt::temp!(t_1553, AssertHelper);
                        Message::ctor(t_1551.p());
                        let a_1552 = t_1551.live() as *const Message;
                        AssertHelper::ctor(
                            t_1553.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            960,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_1553.live(), a_1552);
                    }
                }
            }
            for type_b in rt::values(
                vector_ValueType::begin(&raw mut test_types).__i_,
                vector_ValueType::end(&raw mut test_types).__i_,
            ) {
                rt::local!(gtest_trace_963, ScopedTrace);
                {
                    rt::temp!(t_1555, basic_string<i8>);
                    rt::temp!(t_1554, basic_string<i8>);
                    ScopedTrace::ctor_string_ref(
                        gtest_trace_963,
                        c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                        963,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_1554.p(), c"b = ".as_ptr(), {
                                ValueTypeBase::name(t_1555.p(), &raw const type_b.base);
                                t_1555.live()
                            });
                            t_1554.live()
                        },
                    );
                }
                let _gtest_trace_963 = rt::guard(gtest_trace_963);
                // There may not be any "cycles" in the type hierarchy.
                if IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_a, type_b, module1) && !type_a.op_eq(type_b) {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_b, type_a, module1),
                            ),
                            expected_result: false,
                        };
                        let _gtest_are__169 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_1556, Message);
                                rt::temp!(t_1559, basic_string<i8>);
                                rt::temp!(t_1558, AssertHelper);
                                Message::ctor(t_1556.p());
                                let a_1557 = t_1556.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_1558.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                        __size_: 47,
                                        _of: std::marker::PhantomData,
                                    },
                                    967,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_1559.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"IsSubtypeOf(type_b, type_a, module1)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_1559.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_1558.live(), a_1557);
                            }
                        }
                    }
                }
                // The union of two types is always a super type of both types.
                let union_ab = Union(type_a, type_b, module1).type_;
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            type_a, union_ab, module1,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__170 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1560, Message);
                            rt::temp!(t_1563, basic_string<i8>);
                            rt::temp!(t_1562, AssertHelper);
                            Message::ctor(t_1560.p());
                            let a_1561 = t_1560.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_1562.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                972,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_1563.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(type_a, union_ab, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_1563.live()
                                }),
                            );
                            AssertHelper::op_assign(t_1562.live(), a_1561);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(
                            type_b, union_ab, module1,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__171 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1564, Message);
                            rt::temp!(t_1567, basic_string<i8>);
                            rt::temp!(t_1566, AssertHelper);
                            Message::ctor(t_1564.p());
                            let a_1565 = t_1564.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_1566.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                973,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_1567.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(type_b, union_ab, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_1567.live()
                                }),
                            );
                            AssertHelper::op_assign(t_1566.live(), a_1565);
                        }
                    }
                }
                // The intersection of two types is always a subtype of both types.
                let intersection_ab = Intersection(type_a, type_b, module1).type_;
                {
                    let mut gtest_are_ =
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(intersection_ab, type_a, module1),
                            ),
                            expected_result: true,
                        };
                    let _gtest_are__172 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1568, Message);
                            rt::temp!(t_1571, basic_string<i8>);
                            rt::temp!(t_1570, AssertHelper);
                            Message::ctor(t_1568.p());
                            let a_1569 = t_1568.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_1570.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                977,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_1571.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(intersection_ab, type_a, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_1571.live()
                                }),
                            );
                            AssertHelper::op_assign(t_1570.live(), a_1569);
                        }
                    }
                }
                {
                    let mut gtest_are_ =
                        AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(
                                IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(intersection_ab, type_b, module1),
                            ),
                            expected_result: true,
                        };
                    let _gtest_are__173 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_1572, Message);
                            rt::temp!(t_1575, basic_string<i8>);
                            rt::temp!(t_1574, AssertHelper);
                            Message::ctor(t_1572.p());
                            let a_1573 = t_1572.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_1574.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    __size_: 47,
                                    _of: std::marker::PhantomData,
                                },
                                978,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_1575.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"IsSubtypeOf(intersection_ab, type_b, module1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_1575.live()
                                }),
                            );
                            AssertHelper::op_assign(t_1574.live(), a_1573);
                        }
                    }
                }
                if type_a.base.is_ref() && type_b.base.is_ref() {
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_bool_bool(
                            &raw mut gtest_ar,
                            c"HeapTypesUnrelated(type_a.heap_type(), type_b.heap_type(), module1)".as_ptr(),
                            c"Intersection(type_a.AsNonNull(), type_b.AsNonNull(), module1) .type.is_uninhabited()"
                                .as_ptr(),
                            &HeapTypesUnrelated(type_a.heap_type(), type_b.heap_type(), module1),
                            &Intersection(type_a.AsNonNull(), type_b.AsNonNull(), module1).type_.base.is_uninhabited(),
                        );
                        let _gtest_ar_289 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1576, Message);
                                rt::temp!(t_1578, AssertHelper);
                                Message::ctor(t_1576.p());
                                let a_1577 = t_1576.live() as *const Message;
                                AssertHelper::ctor(
                                    t_1578.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    984,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_1578.live(), a_1577);
                            }
                        }
                    }
                }
                // Test commutativity.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_ValueType(
                        &raw mut gtest_ar,
                        c"union_ab".as_ptr(),
                        c"Union(type_b, type_a, module1).type".as_ptr(),
                        &raw const union_ab,
                        &Union(type_b, type_a, module1).type_,
                    );
                    let _gtest_ar_290 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1579, Message);
                            rt::temp!(t_1581, AssertHelper);
                            Message::ctor(t_1579.p());
                            let a_1580 = t_1579.live() as *const Message;
                            AssertHelper::ctor(
                                t_1581.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                988,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_1581.live(), a_1580);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_ValueType_ValueType(
                        &raw mut gtest_ar,
                        c"intersection_ab".as_ptr(),
                        c"Intersection(type_b, type_a, module1).type".as_ptr(),
                        &raw const intersection_ab,
                        &Intersection(type_b, type_a, module1).type_,
                    );
                    let _gtest_ar_291 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1582, Message);
                            rt::temp!(t_1584, AssertHelper);
                            Message::ctor(t_1582.p());
                            let a_1583 = t_1582.live() as *const Message;
                            AssertHelper::ctor(
                                t_1584.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                989,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_1584.live(), a_1583);
                        }
                    }
                }
                // If the union of a and b is b, then a is a subtype of b, so the
                // intersection has to be a.
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"union_ab == type_b".as_ptr(),
                        c"intersection_ab == type_a".as_ptr(),
                        &union_ab.op_eq(type_b),
                        &intersection_ab.op_eq(type_a),
                    );
                    let _gtest_ar_292 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1585, Message);
                            rt::temp!(t_1587, AssertHelper);
                            Message::ctor(t_1585.p());
                            let a_1586 = t_1585.live() as *const Message;
                            AssertHelper::ctor(
                                t_1587.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                993,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_1587.live(), a_1586);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_bool_bool(
                        &raw mut gtest_ar,
                        c"union_ab == type_b".as_ptr(),
                        c"IsSubtypeOf(type_a, type_b, module1)".as_ptr(),
                        &union_ab.op_eq(type_b),
                        &IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_a, type_b, module1),
                    );
                    let _gtest_ar_293 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1588, Message);
                            rt::temp!(t_1590, AssertHelper);
                            Message::ctor(t_1588.p());
                            let a_1589 = t_1588.live() as *const Message;
                            AssertHelper::ctor(
                                t_1590.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                994,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_1590.live(), a_1589);
                        }
                    }
                }
                for type_c in rt::values(
                    vector_ValueType::begin(&raw mut test_types).__i_,
                    vector_ValueType::end(&raw mut test_types).__i_,
                ) {
                    rt::local!(gtest_trace_997, ScopedTrace);
                    {
                        rt::temp!(t_1592, basic_string<i8>);
                        rt::temp!(t_1591, basic_string<i8>);
                        ScopedTrace::ctor_string_ref(
                            gtest_trace_997,
                            c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                            997,
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_1591.p(), c"c = ".as_ptr(), {
                                    ValueTypeBase::name(t_1592.p(), &raw const type_c.base);
                                    t_1592.live()
                                });
                                t_1591.live()
                            },
                        );
                    }
                    let _gtest_trace_997 = rt::guard(gtest_trace_997);
                    // Test associativity.
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_ValueType_ValueType(
                            &raw mut gtest_ar,
                            c"Union(type_a, Union(type_b, type_c, module1).type, module1).type".as_ptr(),
                            c"Union(union_ab, type_c, module1).type".as_ptr(),
                            &Union(type_a, Union(type_b, type_c, module1).type_, module1).type_,
                            &Union(union_ab, type_c, module1).type_,
                        );
                        let _gtest_ar_294 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1593, Message);
                                rt::temp!(t_1595, AssertHelper);
                                Message::ctor(t_1593.p());
                                let a_1594 = t_1593.live() as *const Message;
                                AssertHelper::ctor(
                                    t_1595.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    1001,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_1595.live(), a_1594);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_ValueType_ValueType(
                            &raw mut gtest_ar,
                            c"Intersection(type_a, Intersection(type_b, type_c, module1).type, module1) .type".as_ptr(),
                            c"Intersection(intersection_ab, type_c, module1).type".as_ptr(),
                            &Intersection(type_a, Intersection(type_b, type_c, module1).type_, module1).type_,
                            &Intersection(intersection_ab, type_c, module1).type_,
                        );
                        let _gtest_ar_295 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_1596, Message);
                                rt::temp!(t_1598, AssertHelper);
                                Message::ctor(t_1596.p());
                                let a_1597 = t_1596.live() as *const Message;
                                AssertHelper::ctor(
                                    t_1598.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                    1006,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_1598.live(), a_1597);
                            }
                        }
                    }
                    // Test transitivity.
                    if IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_a, type_b, module1)
                        && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_b, type_c, module1)
                    {
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(
                                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_a, type_c, module1),
                                ),
                                expected_result: true,
                            };
                            let _gtest_are__174 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_1599, Message);
                                    rt::temp!(t_1602, basic_string<i8>);
                                    rt::temp!(t_1601, AssertHelper);
                                    Message::ctor(t_1599.p());
                                    let a_1600 = t_1599.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_1601.p(),
                                        TestPartResult::kNonFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                            __size_: 47,
                                            _of: std::marker::PhantomData,
                                        },
                                        1011,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_1602.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"IsSubtypeOf(type_a, type_c, module1)".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_1602.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_1601.live(), a_1600);
                                }
                            }
                        }
                    }
                    // The Union(a, b) is the most specific supertype of a and b.
                    // Therefore there may not be any type c that is a supertype of a and b
                    // but not a supertype of their union.
                    if IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_a, type_c, module1)
                        && IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type_b, type_c, module1)
                    {
                        {
                            let mut gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::new_bool_0(
                                    IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(union_ab, type_c, module1),
                                ),
                                expected_result: true,
                            };
                            let _gtest_are__175 = rt::guard(&raw mut gtest_are_);
                            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                {
                                    rt::temp!(t_1603, Message);
                                    rt::temp!(t_1606, basic_string<i8>);
                                    rt::temp!(t_1605, AssertHelper);
                                    Message::ctor(t_1603.p());
                                    let a_1604 = t_1603.live() as *const Message;
                                    AssertHelper::ctor_string_view(
                                        t_1605.p(),
                                        TestPartResult::kNonFatalFailure,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                                            __size_: 47,
                                            _of: std::marker::PhantomData,
                                        },
                                        1019,
                                        <basic_string<i8>>::to_string_view({
                                            GetBoolAssertionFailureMessage(
                                                t_1606.p(),
                                                &raw const gtest_are_.assertion_result,
                                                c"IsSubtypeOf(union_ab, type_c, module1)".as_ptr(),
                                                c"false".as_ptr(),
                                                c"true".as_ptr(),
                                            );
                                            t_1606.live()
                                        }),
                                    );
                                    AssertHelper::op_assign(t_1605.live(), a_1604);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSubtypingTest::ctor(this as *mut WasmSubtypingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSubtypingTest_Subtyping_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSubtypingTest_Subtyping_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSubtypingTest_Subtyping_Test_test_info_() {
    *WasmSubtypingTest_Subtyping_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_936b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSubtypingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Subtyping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSubtypingTest(),
            SuiteApiResolver::<WasmSubtypingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<WasmSubtypingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/subtyping-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_936b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSubtypingTest_Subtyping_Test>>(TestFactoryImpl::<
                    WasmSubtypingTest_Subtyping_Test,
                >::internal_new_5ac9b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSubtypingTest_Subtyping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSubtypingTest::dtor(this as *mut WasmSubtypingTest); }
}

pub static WasmSubtypingTest_Subtyping_Test_TestBody_numeric_types: rt::Const<[ValueType; 7]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 14368 } },
    ValueType { base: ValueTypeBase { bit_field_: 14880 } },
]);

pub static WasmSubtypingTest_Subtyping_Test_TestBody_ref_types: rt::Const<[ValueType; 35]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 5189 } },
    ValueType { base: ValueTypeBase { bit_field_: 8213 } },
    ValueType { base: ValueTypeBase { bit_field_: 8837 } },
    ValueType { base: ValueTypeBase { bit_field_: 9413 } },
    ValueType { base: ValueTypeBase { bit_field_: 4629 } },
    ValueType { base: ValueTypeBase { bit_field_: 5653 } },
    ValueType { base: ValueTypeBase { bit_field_: 6149 } },
    ValueType { base: ValueTypeBase { bit_field_: 3077 } },
    ValueType { base: ValueTypeBase { bit_field_: 4613 } },
    ValueType { base: ValueTypeBase { bit_field_: 3653 } },
    ValueType { base: ValueTypeBase { bit_field_: 9733 } },
    ValueType { base: ValueTypeBase { bit_field_: 11265 } },
    ValueType { base: ValueTypeBase { bit_field_: 6661 } },
    ValueType { base: ValueTypeBase { bit_field_: 2565 } },
    ValueType { base: ValueTypeBase { bit_field_: 1541 } },
    ValueType { base: ValueTypeBase { bit_field_: 7429 } },
    ValueType { base: ValueTypeBase { bit_field_: 2309 } },
    ValueType { base: ValueTypeBase { bit_field_: 7717 } },
    ValueType { base: ValueTypeBase { bit_field_: 4133 } },
    ValueType { base: ValueTypeBase { bit_field_: 135 } },
    ValueType { base: ValueTypeBase { bit_field_: 131 } },
    ValueType { base: ValueTypeBase { bit_field_: 143 } },
    ValueType { base: ValueTypeBase { bit_field_: 139 } },
    ValueType { base: ValueTypeBase { bit_field_: 1223 } },
    ValueType { base: ValueTypeBase { bit_field_: 1219 } },
    ValueType { base: ValueTypeBase { bit_field_: 1231 } },
    ValueType { base: ValueTypeBase { bit_field_: 1227 } },
    ValueType { base: ValueTypeBase { bit_field_: 5703 } },
    ValueType { base: ValueTypeBase { bit_field_: 5699 } },
    ValueType { base: ValueTypeBase { bit_field_: 5711 } },
    ValueType { base: ValueTypeBase { bit_field_: 5707 } },
    ValueType { base: ValueTypeBase { bit_field_: 22791 } },
    ValueType { base: ValueTypeBase { bit_field_: 22787 } },
    ValueType { base: ValueTypeBase { bit_field_: 22799 } },
    ValueType { base: ValueTypeBase { bit_field_: 22795 } },
]);
