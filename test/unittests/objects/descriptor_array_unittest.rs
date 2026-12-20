// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/descriptor-array-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_2fd7, unique_ptr_43d9, unique_ptr_50ed, unique_ptr_d6ff,
};
use crate::lib::__vector::vector::{vector_Handle_Map, vector_Handle_Name};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::base::bit_field::BitField_u32_2_30;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_f628d, base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97,
};
use crate::src::base::vector::{OneByteVector, base_Vector_d161b};
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_IntPtrT;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::common::globals::{JSParameterCount, kTaggedSize};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::code::Code;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::heap_object::{HeapObject, IsMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::name::{IsUniqueName, Name, name_hash_field_type};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{INSERT_TRANSITION, OMIT_TRANSITION, Object};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::property_details::{
    NONE, Representation, kMaxNumberOfDescriptors, property_constness, property_kind,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{ReadOnly, internal_Tagged_c3d49};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_493d5, __Cr_source_location___impl_value_8c789,
    __Cr_source_location___impl_value_923b8, __Cr_source_location___impl_value_ed56e,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::test_utils::{
    TestTransitionsAccessor, TestWithIsolate, WithContextMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn NewNameWithHash(isolate: *mut Isolate, str_: *const i8, hash: u32, is_integer: bool) -> Handle<Name> {
    let hash_field = Name::CreateHashFieldValue(
        hash,
        if is_integer { name_hash_field_type::kIntegerIndex } else { name_hash_field_type::kHash },
    );
    let name = Handle::<Name>::new_T_172::<InternalizedString>(
        FactoryBase::<Factory>::internal_NewOneByteInternalizedString_Vector_const_u8_u32_acd29(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            OneByteVector(str_),
            hash_field,
        ),
    );
    Name::set_raw_hash_field(name.internal_op_arrow_const_e867b().op_arrow(), hash_field);
    rt::check!(IsUniqueName(name.internal_op_deref_const_a21ff()), V8_Fatal, c"IsUniqueName(*name)");
    name
}

pub unsafe fn Call<T: Copy>(
    isolate: *mut Isolate,
    function: DirectHandle<JSFunction>,
    args: Handle<T>,
    args_4: Handle<Name>,
) -> MaybeHandle<Object> {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle<Object>; 2] = [
        DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(args),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(args_4),
    ];
    let receiver = DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
        FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    Execution::Call(
        isolate,
        DirectHandle::<Object>::new_T_669::<JSFunction>(function),
        receiver,
        base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
            &raw mut call_args as *const DirectHandle<Object>,
            nof_args as usize,
        ),
    )
}

pub unsafe fn CheckDescriptorArrayLookups(
    isolate: *mut Isolate,
    map: Handle<Map>,
    names: *mut vector_Handle_Name,
    csa_lookup: DirectHandle<JSFunction>,
) {
    // Test C++ implementation.
    let descriptors = Map::instance_descriptors(map.internal_op_arrow_const_e867b().op_arrow());
    let nof_descriptors = DescriptorArray::number_of_descriptors(descriptors.op_arrow()) as i32;
    let mut i: usize = 0;
    while i < vector_Handle_Name::size(names) {
        let name = (*vector_Handle_Name::op_index(names, i)).internal_op_deref_const_a21ff();
        let index = DescriptorArray::Search(descriptors.op_arrow(), name, nof_descriptors, false);
        rt::check!(index.is_found(), V8_Fatal, c"index.is_found()");
        let _cmp = CmpEQImpl_usize_u32(i, index.as_uint32());
        rt::check!(_cmp, V8_Fatal, c"i == index.as_uint32()");
        i = i.wrapping_add(1);
    }
    // Test CSA implementation.
    if !(*v8_flags.p()).jitless.to_bool() {
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(names) {
            let name_index = DirectHandle::<Object>::internal_new_T_674_f08ef(
                Call::<Map>(isolate, csa_lookup, map, *vector_Handle_Name::op_index(names, i)).ToHandleChecked(),
            );
            rt::check!(
                IsSmi_Tagged_Object(name_index.internal_op_deref_const_1a7e3()),
                V8_Fatal,
                c"IsSmi(*name_index)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                DescriptorArray::ToKeyIndex(i as i32),
                Smi::ToInt(name_index.internal_op_deref_const_1a7e3()),
            );
            rt::check!(_cmp, V8_Fatal, c"DescriptorArray::ToKeyIndex(static_cast<int>(i)) == Smi::ToInt(*name_index)");
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn CheckTransitionArrayLookups(
    isolate: *mut Isolate,
    transitions: Handle<TransitionArray>,
    maps: *mut vector_Handle_Map,
    csa_lookup: DirectHandle<JSFunction>,
) {
    // Test C++ implementation.
    let mut i: usize = 0;
    while i < vector_Handle_Map::size(maps) {
        let expected_map = (*vector_Handle_Map::op_index(maps, i)).internal_op_deref_const_a21ff();
        let name = DescriptorArray::GetKey(
            Map::instance_descriptors(expected_map.op_arrow()).op_arrow(),
            Map::LastAdded(expected_map.op_arrow()),
        );
        let map = TransitionArray::SearchAndGetTargetForTesting(
            transitions.internal_op_arrow_const_e867b().op_arrow(),
            property_kind::kData,
            name,
            NONE,
        );
        rt::check!(!map.base.is_null(), V8_Fatal, c"!map.is_null()");
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(expected_map, map);
        rt::check!(_cmp, V8_Fatal, c"expected_map == map");
        i = i.wrapping_add(1);
    }
    // Test CSA implementation.
    if !(*v8_flags.p()).jitless.to_bool() {
        let mut i: usize = 0;
        while i < vector_Handle_Map::size(maps) {
            let expected_map = DirectHandle::<Map>::internal_new_T_674_f08ef(*vector_Handle_Map::op_index(maps, i));
            let name = Handle::<Name>::internal_new_T_Isolate_ptr_8d6f3(
                DescriptorArray::GetKey(
                    Map::instance_descriptors(expected_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    Map::LastAdded(expected_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                ),
                isolate,
            );
            let transition_map = DirectHandle::<Object>::internal_new_T_674_f08ef(
                Call::<TransitionArray>(isolate, csa_lookup, transitions, name).ToHandleChecked(),
            );
            rt::check!(IsMap(transition_map.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsMap(*transition_map)");
            let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<Map>(
                expected_map.internal_op_deref_const_6bcd5(),
                transition_map.internal_op_deref_const_1a7e3(),
            );
            rt::check!(_cmp, V8_Fatal, c"*expected_map == *transition_map");
            i = i.wrapping_add(1);
        }
    }
}

/// Creates function with (Map, Name) arguments. Returns Smi with the index of
/// the name value of the found descriptor (DescriptorArray::ToKeyIndex())
/// or null otherwise.
pub unsafe fn CreateCsaDescriptorArrayLookup(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
    // We are not allowed to generate code in jitless mode.
    if (*v8_flags.p()).jitless.to_bool() {
        return DirectHandle::<JSFunction>::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let mut result_function =
        Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(<internal_Tagged_c3d49<JSFunction>>::new(), isolate);
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let map = CodeAssembler::Parameter_Map(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_923b8.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ed56e.p() }),
        );
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_name_index,
            m as *mut CodeAssembler,
        );
        let _var_name_index = rt::guard(var_name_index);
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(m, map);
        let descriptors = CodeStubAssembler::LoadMapDescriptors(m, map);
        CodeStubAssembler::DescriptorLookup(
            m,
            unique_name,
            descriptors,
            bit_field3,
            if_found,
            var_name_index,
            if_not_found,
        );
        CodeStubAssembler::Bind(m, if_found);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                m,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
            )),
        );
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(m)),
        );
    }
    {
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        // Copy function value to a handle created in the outer handle scope.
        Handle::<JSFunction>::PatchValue(&raw mut result_function, (*ft).function.internal_op_deref_const_a21ff());
    }
    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(result_function)
}

/// Creates function with (TransitionArray, Name) arguments. Returns transition
/// map if transition is found or null otherwise.
pub unsafe fn CreateCsaTransitionArrayLookup(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
    // We are not allowed to generate code in jitless mode.
    if (*v8_flags.p()).jitless.to_bool() {
        return DirectHandle::<JSFunction>::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let mut result_function =
        Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(<internal_Tagged_c3d49<JSFunction>>::new(), isolate);
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    {
        rt::local!(m, CodeStubAssembler);
        CodeStubAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
        let _m = rt::guard(m);
        let transitions = CodeAssembler::Parameter_TransitionArray(
            m as *mut CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_493d5.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            m as *mut CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c789.p() }),
        );
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_not_found, m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_name_index,
            m as *mut CodeAssembler,
        );
        let _var_name_index = rt::guard(var_name_index);
        CodeStubAssembler::TransitionLookup(m, unique_name, transitions, if_found, var_name_index, if_not_found);
        CodeStubAssembler::Bind(m, if_found);
        const { assert!(property_kind::kData == 0) };
        const { assert!(NONE as i32 == 0) };
        let kKeyToTargetOffset = (TransitionArray::kEntryTargetIndex - TransitionArray::kEntryKeyIndex) * kTaggedSize;
        let transition_map =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
                m as *mut CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak(
                    m,
                    CodeStubAssembler::internal_LoadArrayElement_T_i32_T_i32_3096_a0579::<TransitionArray, IntPtrT>(
                        m,
                        transitions,
                        WeakFixedArray::OffsetOfDataStart_WeakFixedArray(),
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                        kKeyToTargetOffset,
                    ),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::Return_TNode_Object(m as *mut CodeAssembler, TNode::<Object>::new_T::<Map>(transition_map));
        CodeStubAssembler::Bind(m, if_not_found);
        CodeAssembler::Return_TNode_Object(
            m as *mut CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(m)),
        );
    }
    {
        rt::local!(ft, FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            ft,
            isolate,
            DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
            kNumParams,
        );
        // Copy function value to a handle created in the outer handle scope.
        Handle::<JSFunction>::PatchValue(&raw mut result_function, (*ft).function.internal_op_deref_const_a21ff());
    }
    DirectHandle::<JSFunction>::internal_new_T_674_f08ef(result_function)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_vtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test),
    pub delete: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test),
    pub SetUp: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test),
    pub TearDown: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test),
    pub TestBody: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test),
    pub Setup: unsafe fn(
        *mut DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_vtable {
        destroy: DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test::dtor,
        delete: |p0| unsafe {
            DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        // Use the same hash value for all names.
        let hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::base_kMax_dfe65) as u32;
        for i in 0..kMaxNumberOfDescriptors / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create descriptor array with the created names by appending fields to some
        // map. DescriptorArray marking relies on the fact that it's attached to an
        // owning map.
        let mut map = Map::Create(isolate, 0);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(&raw const names) {
            map = Map::CopyWithField(
                isolate,
                DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                DirectHandle::<Name>::internal_new_T_674_f08ef(*vector_Handle_Name::op_index(&raw mut names, i)),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            i = i.wrapping_add(1);
        }
        let csa_lookup = CreateCsaDescriptorArrayLookup(isolate);
        CheckDescriptorArrayLookups(isolate, map, &raw mut names, csa_lookup);
        // Sort descriptor array and check it again.
        DescriptorArray::Sort(Map::instance_descriptors(map.internal_op_arrow_const_e867b().op_arrow()).op_arrow());
        CheckDescriptorArrayLookups(isolate, map, &raw mut names, csa_lookup);
    }
}

pub static DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_test_info_() {
    *DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50ed);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DescriptorArrayHashCollisionMassive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_50ed::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test>,
                >(TestFactoryImpl::<
                    DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test,
                >::internal_new_ee774());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_DescriptorArrayHashCollision_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_DescriptorArrayHashCollision_Test_vtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollision_Test),
    pub delete: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollision_Test),
    pub SetUp: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollision_Test),
    pub TearDown: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollision_Test),
    pub TestBody: unsafe fn(*mut DescriptorArrayTest_DescriptorArrayHashCollision_Test),
    pub Setup: unsafe fn(
        *mut DescriptorArrayTest_DescriptorArrayHashCollision_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DescriptorArrayTest_DescriptorArrayHashCollision_Test_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTest_DescriptorArrayHashCollision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTest_DescriptorArrayHashCollision_Test_vtable {
        destroy: DescriptorArrayTest_DescriptorArrayHashCollision_Test::dtor,
        delete: |p0| unsafe {
            DescriptorArrayTest_DescriptorArrayHashCollision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DescriptorArrayTest_DescriptorArrayHashCollision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DescriptorArrayTest_DescriptorArrayHashCollision_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_DescriptorArrayHashCollision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        let mut hash: u32 = 0;
        for i in 0..kMaxNumberOfDescriptors / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::base_kMax_dfe65) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create descriptor array with the created names by appending fields to some
        // map. DescriptorArray marking relies on the fact that it's attached to an
        // owning map.
        let mut map = Map::Create(isolate, 0);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(&raw const names) {
            map = Map::CopyWithField(
                isolate,
                DirectHandle::<Map>::internal_new_T_674_f08ef(map),
                DirectHandle::<Name>::internal_new_T_674_f08ef(*vector_Handle_Name::op_index(&raw mut names, i)),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                OMIT_TRANSITION,
            )
            .ToHandleChecked();
            i = i.wrapping_add(1);
        }
        let csa_lookup = CreateCsaDescriptorArrayLookup(isolate);
        CheckDescriptorArrayLookups(isolate, map, &raw mut names, csa_lookup);
        // Sort descriptor array and check it again.
        DescriptorArray::Sort(Map::instance_descriptors(map.internal_op_arrow_const_e867b().op_arrow()).op_arrow());
        CheckDescriptorArrayLookups(isolate, map, &raw mut names, csa_lookup);
    }
}

pub static DescriptorArrayTest_DescriptorArrayHashCollision_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_DescriptorArrayHashCollision_Test_test_info_() {
    *DescriptorArrayTest_DescriptorArrayHashCollision_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DescriptorArrayHashCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_d6ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DescriptorArrayTest_DescriptorArrayHashCollision_Test>>(
                    TestFactoryImpl::<DescriptorArrayTest_DescriptorArrayHashCollision_Test>::internal_new_6168f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_DescriptorArrayHashCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_vtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test),
    pub delete: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test),
    pub SetUp: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test),
    pub TearDown: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test),
    pub TestBody: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test),
    pub Setup: unsafe fn(
        *mut DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_vtable {
        destroy: DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test::dtor,
        delete: |p0| unsafe {
            DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        // Use the same hash value for all names.
        let hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::base_kMax_dfe65) as u32;
        for i in 0..TransitionsAccessor::kMaxNumberOfTransitions / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create transitions for each name.
        let root_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
        let mut maps = vector_Handle_Map::new();
        let _maps = rt::guard(&raw mut maps);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(&raw const names) {
            let map = Map::CopyWithField(
                isolate,
                root_map,
                DirectHandle::<Name>::internal_new_T_674_f08ef(*vector_Handle_Name::op_index(&raw mut names, i)),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
            vector_Handle_Map::__Cr_push_back_T_7444b(&raw mut maps, map);
            i = i.wrapping_add(1);
        }
        let csa_lookup = CreateCsaTransitionArrayLookup(isolate);
        let transition_array = Handle::<TransitionArray>::internal_new_T_Isolate_ptr_8d6f3(
            TestTransitionsAccessor::transitions(&mut TestTransitionsAccessor::new(isolate, root_map)),
            isolate,
        );
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
        // Sort transition array and check it again.
        TransitionArray::Sort(transition_array.internal_op_arrow_const_e867b().op_arrow(), false);
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
    }
}

pub static DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_test_info_() {
    *DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fd7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArrayHashCollisionMassive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                326,
            ),
            unique_ptr_2fd7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test>,
                >(TestFactoryImpl::<
                    DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test,
                >::internal_new_4c204());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_TransitionArrayHashCollision_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_TransitionArrayHashCollision_Test_vtable {
    pub destroy: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollision_Test),
    pub delete: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollision_Test),
    pub SetUp: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollision_Test),
    pub TearDown: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollision_Test),
    pub TestBody: unsafe fn(*mut DescriptorArrayTest_TransitionArrayHashCollision_Test),
    pub Setup: unsafe fn(
        *mut DescriptorArrayTest_TransitionArrayHashCollision_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DescriptorArrayTest_TransitionArrayHashCollision_Test_VTABLE: rt::Const<(
    rt::VTable<DescriptorArrayTest_TransitionArrayHashCollision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DescriptorArrayTest_TransitionArrayHashCollision_Test_vtable {
        destroy: DescriptorArrayTest_TransitionArrayHashCollision_Test::dtor,
        delete: |p0| unsafe {
            DescriptorArrayTest_TransitionArrayHashCollision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DescriptorArrayTest_TransitionArrayHashCollision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DescriptorArrayTest_TransitionArrayHashCollision_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_TransitionArrayHashCollision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        // Use the same hash value for all names.
        let mut hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::base_kMax_dfe65) as u32;
        for i in 0..TransitionsAccessor::kMaxNumberOfTransitions / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::base_kMax_dfe65) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer = (i & 1) != 0;
            let second_is_integer = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_T_780bf(
                &raw mut names,
                NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create transitions for each name.
        let root_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
        let mut maps = vector_Handle_Map::new();
        let _maps = rt::guard(&raw mut maps);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(&raw const names) {
            let map = Map::CopyWithField(
                isolate,
                root_map,
                DirectHandle::<Name>::internal_new_T_674_f08ef(*vector_Handle_Name::op_index(&raw mut names, i)),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
            vector_Handle_Map::__Cr_push_back_T_7444b(&raw mut maps, map);
            i = i.wrapping_add(1);
        }
        let csa_lookup = CreateCsaTransitionArrayLookup(isolate);
        let transition_array = Handle::<TransitionArray>::internal_new_T_Isolate_ptr_8d6f3(
            TestTransitionsAccessor::transitions(&mut TestTransitionsAccessor::new(isolate, root_map)),
            isolate,
        );
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
        // Sort transition array and check it again.
        TransitionArray::Sort(transition_array.internal_op_arrow_const_e867b().op_arrow(), false);
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
    }
}

pub static DescriptorArrayTest_TransitionArrayHashCollision_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_TransitionArrayHashCollision_Test_test_info_() {
    *DescriptorArrayTest_TransitionArrayHashCollision_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_43d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArrayHashCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_43d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DescriptorArrayTest_TransitionArrayHashCollision_Test>>(
                    TestFactoryImpl::<DescriptorArrayTest_TransitionArrayHashCollision_Test>::internal_new_21456(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_TransitionArrayHashCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
