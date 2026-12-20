// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/descriptor-array-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::base::bit_field::BitField_u32_2_30;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::vector::{OneByteVector, Vector_const_DirectHandle_Object};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, TypedCodeAssemblerVariable_IntPtrT,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::TNode_Object;
use crate::src::common::globals::{JSParameterCount, kTaggedSize};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel};
use crate::src::copies::base::logging::{CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref, CmpEQImpl_usize_u32};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_JSFunction, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, HandleScope,
    Handle_JSFunction, Handle_Map, Handle_Name, Handle_TransitionArray,
};
use crate::src::handles::maybe_handles::MaybeHandle_Object;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::heap_object::IsMap;
use crate::src::objects::map::Map;
use crate::src::objects::name::{IsUniqueName, Name, name_hash_field_type};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{INSERT_TRANSITION, OMIT_TRANSITION};
use crate::src::objects::property_details::{
    NONE, Representation, kMaxNumberOfDescriptors, property_constness, property_kind,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_JSFunction, Tagged_Map, Tagged_Name};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::lib::__vector::vector::vector_Handle_Name;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_8ad2_712_48ad2, make_unique_017f, make_unique_468e, make_unique_f178, unique_ptr_2fd7,
    unique_ptr_43d9, unique_ptr_50ed, unique_ptr_d6ff,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_Map;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_493d5, __Cr_source_location___impl_value_8c789,
    __Cr_source_location___impl_value_923b8, __Cr_source_location___impl_value_ed56e,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_Tagged_Map_ref_Tagged_Object_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContext, SuiteApiResolver_TestWithNativeContext,
};
use crate::test_::unittests::test_utils::{TestTransitionsAccessor, TestWithNativeContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn NewNameWithHash(isolate: *mut Isolate, str_: *const i8, hash: u32, is_integer: bool) -> Handle_Name {
    let hash_field = Name::CreateHashFieldValue(
        hash,
        if is_integer { name_hash_field_type::kIntegerIndex } else { name_hash_field_type::kHash },
    );
    let name = Handle_Name::new_InternalizedString(FactoryBase_Factory::NewOneByteInternalizedString(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        OneByteVector(str_),
        hash_field,
    ));
    Name::set_raw_hash_field(name.op_arrow().op_arrow(), hash_field);
    rt::check!(IsUniqueName(name.op_deref()), V8_Fatal, c"IsUniqueName(*name)");
    name
}

pub unsafe fn Call_Handle_Map_Handle_Name(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    args: Handle_Map,
    args_4: Handle_Name,
) -> MaybeHandle_Object {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle_Object; 2] =
        [DirectHandle_Object::new_Map(args), DirectHandle_Object::new_Name(args_4)];
    let receiver = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    Execution::Call(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
        receiver,
        Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
            &raw mut call_args as *const DirectHandle_Object,
            nof_args as usize,
        ),
    )
}

pub unsafe fn Call_e999(
    isolate: *mut Isolate,
    function: DirectHandle_JSFunction,
    args: Handle_TransitionArray,
    args_4: Handle_Name,
) -> MaybeHandle_Object {
    let nof_args: i32 = 2;
    let mut call_args: [DirectHandle_Object; 2] =
        [DirectHandle_Object::new_TransitionArray(args), DirectHandle_Object::new_Name(args_4)];
    let receiver = DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ));
    Execution::Call(
        isolate,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
        receiver,
        Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
            &raw mut call_args as *const DirectHandle_Object,
            nof_args as usize,
        ),
    )
}

pub unsafe fn CheckDescriptorArrayLookups(
    isolate: *mut Isolate,
    map: Handle_Map,
    names: *mut vector_Handle_Name,
    csa_lookup: DirectHandle_JSFunction,
) {
    // Test C++ implementation.
    let descriptors = Map::instance_descriptors(map.op_arrow().op_arrow());
    let nof_descriptors = DescriptorArray::number_of_descriptors(descriptors.op_arrow()) as i32;
    let mut i: usize = 0;
    while i < vector_Handle_Name::size(names) {
        let name: Tagged_Name = (*vector_Handle_Name::op_index(names, i)).op_deref();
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
            let name_index = DirectHandle_Object::new_Object(
                Call_Handle_Map_Handle_Name(isolate, csa_lookup, map, *vector_Handle_Name::op_index(names, i))
                    .ToHandleChecked(),
            );
            rt::check!(IsSmi_Tagged_Object(name_index.op_deref()), V8_Fatal, c"IsSmi(*name_index)");
            let _cmp = CmpEQImpl_i32_i32(DescriptorArray::ToKeyIndex(i as i32), Smi::ToInt(name_index.op_deref()));
            rt::check!(_cmp, V8_Fatal, c"DescriptorArray::ToKeyIndex(static_cast<int>(i)) == Smi::ToInt(*name_index)");
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn CheckTransitionArrayLookups(
    isolate: *mut Isolate,
    transitions: Handle_TransitionArray,
    maps: *mut vector_Handle_Map,
    csa_lookup: DirectHandle_JSFunction,
) {
    // Test C++ implementation.
    let mut i: usize = 0;
    while i < vector_Handle_Map::size(maps) {
        let expected_map: Tagged_Map = (*vector_Handle_Map::op_index(maps, i)).op_deref();
        let name = DescriptorArray::GetKey(
            Map::instance_descriptors(expected_map.op_arrow()).op_arrow(),
            Map::LastAdded(expected_map.op_arrow()),
        );
        let map = TransitionArray::SearchAndGetTargetForTesting(
            transitions.op_arrow().op_arrow(),
            property_kind::kData,
            name,
            NONE,
        );
        rt::check!(!map.base.is_null(), V8_Fatal, c"!map.is_null()");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(expected_map, map);
        rt::check!(_cmp, V8_Fatal, c"expected_map == map");
        i = i.wrapping_add(1);
    }
    // Test CSA implementation.
    if !(*v8_flags.p()).jitless.to_bool() {
        let mut i: usize = 0;
        while i < vector_Handle_Map::size(maps) {
            let expected_map = DirectHandle_Map::new_Map(*vector_Handle_Map::op_index(maps, i));
            let name = Handle_Name::new_Tagged_Name_Isolate_ptr(
                DescriptorArray::GetKey(
                    Map::instance_descriptors(expected_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    Map::LastAdded(expected_map.op_arrow().op_arrow().op_arrow()),
                ),
                isolate,
            );
            let transition_map =
                DirectHandle_Object::new_Object(Call_e999(isolate, csa_lookup, transitions, name).ToHandleChecked());
            rt::check!(IsMap(transition_map.op_deref()), V8_Fatal, c"IsMap(*transition_map)");
            let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Object_ref(expected_map.op_deref(), transition_map.op_deref());
            rt::check!(_cmp, V8_Fatal, c"*expected_map == *transition_map");
            i = i.wrapping_add(1);
        }
    }
}

// Creates function with (Map, Name) arguments. Returns Smi with the index of
// the name value of the found descriptor (DescriptorArray::ToKeyIndex())
// or null otherwise.
pub unsafe fn CreateCsaDescriptorArrayLookup(isolate: *mut Isolate) -> DirectHandle_JSFunction {
    // We are not allowed to generate code in jitless mode.
    if (*v8_flags.p()).jitless.to_bool() {
        return DirectHandle_JSFunction::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let mut result_function = Handle_JSFunction::new_Tagged_JSFunction(Tagged_JSFunction::new(), isolate);
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let map = CodeAssembler::Parameter_Map(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_923b8.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ed56e.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut m as *mut CodeAssembler);
        let _var_name_index = rt::guard(&raw mut var_name_index);
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut m, map);
        let descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut m, map);
        CodeStubAssembler::DescriptorLookup(
            &raw mut m,
            unique_name,
            descriptors,
            bit_field3,
            &raw mut if_found,
            &raw mut var_name_index,
            &raw mut if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiTag(
                &raw mut m,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
            )),
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(&raw mut m)),
        );
    }
    {
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        // Copy function value to a handle created in the outer handle scope.
        Handle_JSFunction::PatchValue(&raw mut result_function, ft.function.op_deref());
    }
    DirectHandle_JSFunction::new_JSFunction(result_function)
}

// Creates function with (TransitionArray, Name) arguments. Returns transition
// map if transition is found or null otherwise.
pub unsafe fn CreateCsaTransitionArrayLookup(isolate: *mut Isolate) -> DirectHandle_JSFunction {
    // We are not allowed to generate code in jitless mode.
    if (*v8_flags.p()).jitless.to_bool() {
        return DirectHandle_JSFunction::new();
    }
    // Preallocate handle for the result in the current handle scope.
    let mut result_function = Handle_JSFunction::new_Tagged_JSFunction(Tagged_JSFunction::new(), isolate);
    let kNumParams: i32 = 2;
    let mut asm_tester = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(&raw mut asm_tester);
    {
        let mut m = rt::room!(CodeStubAssembler);
        CodeStubAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut asm_tester));
        let _m = rt::guard(&raw mut m);
        let transitions = CodeAssembler::Parameter_TransitionArray(
            &raw mut m.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_493d5.p() }),
        );
        let unique_name = CodeAssembler::Parameter_Name(
            &raw mut m.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c789.p() }),
        );
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut if_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_found, &raw mut m as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_found = rt::guard(&raw mut if_found);
        let mut if_not_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_found,
            &raw mut m as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(&raw mut if_not_found);
        let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_name_index, &raw mut m as *mut CodeAssembler);
        let _var_name_index = rt::guard(&raw mut var_name_index);
        CodeStubAssembler::TransitionLookup(
            &raw mut m,
            unique_name,
            transitions,
            &raw mut if_found,
            &raw mut var_name_index,
            &raw mut if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_found);
        let kKeyToTargetOffset: i32 =
            (TransitionArray::kEntryTargetIndex - TransitionArray::kEntryKeyIndex) * kTaggedSize;
        let transition_map =
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                &raw mut m.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak(
                    &raw mut m,
                    CodeStubAssembler::LoadArrayElement_TransitionArray_2c96(
                        &raw mut m,
                        transitions,
                        WeakFixedArray::OffsetOfDataStart_WeakFixedArray(),
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                        kKeyToTargetOffset,
                    ),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::Return_TNode_Object(&raw mut m.base_CodeAssembler, TNode_Object::new_Map(transition_map));
        CodeStubAssembler::Bind(&raw mut m, &raw mut if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Null(CodeStubAssembler::NullConstant(&raw mut m)),
        );
    }
    {
        let mut ft = rt::room!(FunctionTester);
        FunctionTester::ctor_DirectHandle_Code(
            &raw mut ft,
            isolate,
            DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut asm_tester)),
            kNumParams,
        );
        // Copy function value to a handle created in the outer handle scope.
        Handle_JSFunction::PatchValue(&raw mut result_function, ft.function.op_deref());
    }
    DirectHandle_JSFunction::new_JSFunction(result_function)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        // Use the same hash value for all names.
        let hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::kMax) as u32;
        for i in 0..kMaxNumberOfDescriptors / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer: bool = (i & 1) != 0;
            let second_is_integer: bool = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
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
                DirectHandle_Map::new_Map(map),
                DirectHandle_Name::new_Name(*vector_Handle_Name::op_index(&raw mut names, i)),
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
        DescriptorArray::Sort(Map::instance_descriptors(map.op_arrow().op_arrow()).op_arrow());
        CheckDescriptorArrayLookups(isolate, map, &raw mut names, csa_lookup);
    }
}

pub static DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_test_info_() {
    *DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50ed);
        string::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DescriptorArrayHashCollisionMassive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_50ed::release({
                *t_4.p() = make_unique_468e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_DescriptorArrayHashCollisionMassive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_DescriptorArrayHashCollision_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_DescriptorArrayHashCollision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        let mut hash: u32 = 0;
        for i in 0..kMaxNumberOfDescriptors / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::kMax) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer: bool = (i & 1) != 0;
            let second_is_integer: bool = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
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
                DirectHandle_Map::new_Map(map),
                DirectHandle_Name::new_Name(*vector_Handle_Name::op_index(&raw mut names, i)),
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
        DescriptorArray::Sort(Map::instance_descriptors(map.op_arrow().op_arrow()).op_arrow());
        CheckDescriptorArrayLookups(isolate, map, &raw mut names, csa_lookup);
    }
}

pub static DescriptorArrayTest_DescriptorArrayHashCollision_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_DescriptorArrayHashCollision_Test_test_info_() {
    *DescriptorArrayTest_DescriptorArrayHashCollision_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6ff);
        string::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DescriptorArrayHashCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_d6ff::release({
                *t_4.p() = make_unique_f178();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_DescriptorArrayHashCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        // Use the same hash value for all names.
        let hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::kMax) as u32;
        for i in 0..TransitionsAccessor::kMaxNumberOfTransitions / 2 {
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer: bool = (i & 1) != 0;
            let second_is_integer: bool = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create transitions for each name.
        let root_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let mut maps = vector_Handle_Map::new();
        let _maps = rt::guard(&raw mut maps);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(&raw const names) {
            let map: Handle_Map = Map::CopyWithField(
                isolate,
                root_map,
                DirectHandle_Name::new_Name(*vector_Handle_Name::op_index(&raw mut names, i)),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
            vector_Handle_Map::push_back(&raw mut maps, &raw const map);
            i = i.wrapping_add(1);
        }
        let csa_lookup = CreateCsaTransitionArrayLookup(isolate);
        let transition_array = Handle_TransitionArray::new_Tagged_TransitionArray(
            TestTransitionsAccessor::transitions(&mut TestTransitionsAccessor::new(isolate, root_map)),
            isolate,
        );
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
        // Sort transition array and check it again.
        TransitionArray::Sort(transition_array.op_arrow().op_arrow(), false);
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
    }
}

pub static DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_test_info_() {
    *DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2fd7);
        string::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArrayHashCollisionMassive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    326,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                326,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                326,
            ),
            unique_ptr_2fd7::release({
                *t_4.p() = __Cr_make_unique_8ad2_712_48ad2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_TransitionArrayHashCollisionMassive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayTest_TransitionArrayHashCollision_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const DescriptorArrayTest_TransitionArrayHashCollision_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut names = vector_Handle_Name::new();
        let _names = rt::guard(&raw mut names);
        // Use the same hash value for all names.
        let mut hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::kMax) as u32;
        for i in 0..TransitionsAccessor::kMaxNumberOfTransitions / 2 {
            if i % 2 == 0 {
                // Change hash value for every pair of names.
                hash = Isolate::GenerateIdentityHash(isolate, BitField_u32_2_30::kMax) as u32;
            }
            // Add pairs of names having the same base hash value but having different
            // values of is_integer bit.
            let first_is_integer: bool = (i & 1) != 0;
            let second_is_integer: bool = (i & 2) != 0;
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"a".as_ptr(), hash, first_is_integer),
            );
            vector_Handle_Name::__Cr_push_back_Handle_Name_ref_94b1d(
                &raw mut names,
                &mut NewNameWithHash(isolate, c"b".as_ptr(), hash, second_is_integer),
            );
        }
        // Create transitions for each name.
        let root_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let mut maps = vector_Handle_Map::new();
        let _maps = rt::guard(&raw mut maps);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < vector_Handle_Name::size(&raw const names) {
            let map: Handle_Map = Map::CopyWithField(
                isolate,
                root_map,
                DirectHandle_Name::new_Name(*vector_Handle_Name::op_index(&raw mut names, i)),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Tagged(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
            vector_Handle_Map::push_back(&raw mut maps, &raw const map);
            i = i.wrapping_add(1);
        }
        let csa_lookup = CreateCsaTransitionArrayLookup(isolate);
        let transition_array = Handle_TransitionArray::new_Tagged_TransitionArray(
            TestTransitionsAccessor::transitions(&mut TestTransitionsAccessor::new(isolate, root_map)),
            isolate,
        );
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
        // Sort transition array and check it again.
        TransitionArray::Sort(transition_array.op_arrow().op_arrow(), false);
        CheckTransitionArrayLookups(isolate, transition_array, &raw mut maps, csa_lookup);
    }
}

pub static DescriptorArrayTest_TransitionArrayHashCollision_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DescriptorArrayTest_TransitionArrayHashCollision_Test_test_info_() {
    *DescriptorArrayTest_TransitionArrayHashCollision_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_43d9);
        string::ctor_0(t_1.p(), c"DescriptorArrayTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionArrayHashCollision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    378,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                378,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/descriptor-array-unittest.cc".as_ptr(),
                378,
            ),
            unique_ptr_43d9::release({
                *t_4.p() = make_unique_017f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DescriptorArrayTest_TransitionArrayHashCollision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}
