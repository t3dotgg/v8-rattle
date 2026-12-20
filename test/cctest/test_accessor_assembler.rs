// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-accessor-assembler.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_Handle_JSObject, vector_Handle_Name, vector_Handle_Object};
use crate::lib::ios::{dec, hex};
use crate::lib::source_location::source_location;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_MaybeObject;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, IntPtrT, IntegralT, TNode};
use crate::src::common::globals::{JSParameterCount, allocation_type, branch_hint, new_js_object_type};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, TypedCodeAssemblerVariable};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::ic::stub_cache::{StubCache, StubCache_Table};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::code::Code;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Union_Smi_Cell};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_Object_aab6};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    __Cr_source_location___impl_value_0dd1c, __Cr_source_location___impl_value_2a480,
    __Cr_source_location___impl_value_70143, __Cr_source_location___impl_value_99f31,
    __Cr_source_location___impl_value_f618a, __Cr_source_location___impl_value_ff1f9,
};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref;
use rt::offset_of;

pub unsafe fn TestStubCacheOffsetCalculation(table: StubCache_Table) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    rt::local!(data, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(data, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _data = rt::guard(data);
    rt::local!(m, AccessorAssembler);
    AccessorAssembler::ctor(m, CodeAssemblerTester::state(data));
    let _m = rt::guard(m);
    let name = CodeAssembler::Parameter_Name(
        &raw mut (*m).base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0dd1c.p() }),
    );
    let map = CodeAssembler::Parameter_Map(
        &raw mut (*m).base.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff1f9.p() }),
    );
    let primary_offset = AccessorAssembler::StubCachePrimaryOffsetForTesting(m, name, map);
    let result: TNode<IntPtrT> = if table == StubCache::kPrimary {
        primary_offset
    } else {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(StubCache::kSecondary, table);
        rt::check!(_cmp, V8_Fatal, c"StubCache::kSecondary == table");
        AccessorAssembler::StubCacheSecondaryOffsetForTesting(m, name, map)
    };
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(m as *mut CodeStubAssembler, result)),
    );
    let code = DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(data));
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(ft, code, kNumParams);
    let _ft = rt::guard(ft);
    let factory = Isolate::factory(isolate);
    let mut names: [Handle<Name>; 10] = [
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bb".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ccc".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dddd".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"eeeee".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"name".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle::<Name>::new_T_172::<Symbol>(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut maps: [Handle<Map>; 10] = [
        FactoryBase::<Factory>::internal_cell_map_80b55(factory as *mut FactoryBase<Factory>),
        Map::Create(isolate, 0),
        FactoryBase::<Factory>::internal_meta_map_46546(factory as *mut FactoryBase<Factory>),
        FactoryBase::<Factory>::internal_instruction_stream_map_49ebe(factory as *mut FactoryBase<Factory>),
        Map::Create(isolate, 0),
        FactoryBase::<Factory>::internal_hash_table_map_5d6d9(factory as *mut FactoryBase<Factory>),
        FactoryBase::<Factory>::internal_symbol_map_ef026(factory as *mut FactoryBase<Factory>),
        FactoryBase::<Factory>::internal_seq_two_byte_string_map_9a0f4(factory as *mut FactoryBase<Factory>),
        Map::Create(isolate, 0),
        FactoryBase::<Factory>::internal_sloppy_arguments_elements_map_c43bb(factory as *mut FactoryBase<Factory>),
    ];
    let mut name_index: usize = 0;
    while name_index < rt::len(&raw const names) {
        let name = *(&raw mut names as *mut Handle<Name>).add(name_index);
        let mut map_index: usize = 0;
        while map_index < rt::len(&raw const maps) {
            let map = *(&raw mut maps as *mut Handle<Map>).add(map_index);
            let primary_offset = StubCache::PrimaryOffsetForTesting(
                name.internal_op_deref_const_a21ff(),
                map.internal_op_deref_const_a21ff(),
            );
            let expected_result: i32 = if table == StubCache::kPrimary {
                primary_offset
            } else {
                StubCache::SecondaryOffsetForTesting(
                    name.internal_op_deref_const_a21ff(),
                    map.internal_op_deref_const_a21ff(),
                )
            };
            let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
                FunctionTester::Call_T_T_37::<Name, Map>(ft, name, map).ToHandleChecked(),
            );
            let expected = Smi::FromInt(expected_result & Smi::kMaxValue);
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
                expected,
                Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == Cast<Smi>(*result)");
            map_index += 1;
        }
        name_index += 1;
    }
}

pub unsafe fn TestStubCachePrimaryOffset() { TestStubCacheOffsetCalculation(StubCache::kPrimary); }

pub static register_test_StubCachePrimaryOffset: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StubCachePrimaryOffset() {
    CcTest::ctor(
        register_test_StubCachePrimaryOffset.p(),
        Some(TestStubCachePrimaryOffset),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"StubCachePrimaryOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StubCachePrimaryOffset.p());
}

pub unsafe fn TestStubCacheSecondaryOffset() { TestStubCacheOffsetCalculation(StubCache::kSecondary); }

pub static register_test_StubCacheSecondaryOffset: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_StubCacheSecondaryOffset() {
    CcTest::ctor(
        register_test_StubCacheSecondaryOffset.p(),
        Some(TestStubCacheSecondaryOffset),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"StubCacheSecondaryOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_StubCacheSecondaryOffset.p());
}

/// Here we create a dummy handler object. With pointer compression, it is
/// important that this lives in the regular cage (not the code cage), as
/// we will store such objects to the StubCache which expects it to be so.
pub unsafe fn CreateDummyHandler() -> Handle<DataHandler> {
    let isolate = CcTest::InitIsolateOnce();
    let result = Handle::<DataHandler>::new_T_172::<LoadHandler>(Factory::NewLoadHandler(
        Isolate::factory(isolate),
        1,
        allocation_type::kOld,
    ));
    DataHandler::set_smi_handler(result.internal_op_arrow_const_e867b().op_arrow(), Smi::zero());
    DataHandler::set_validity_cell(
        result.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Union_Smi_Cell::internal_new_Tagged_Smi_674_36c61(Smi::zero()),
        UPDATE_WRITE_BARRIER,
    );
    DataHandler::set_data1(
        result.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
        UPDATE_WRITE_BARRIER,
    );
    result
}

pub unsafe fn TestBasicStubCache() {
    let isolate = CcTest::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(stub_cache, StubCache);
    StubCache::ctor(stub_cache, isolate);
    StubCache::Clear(stub_cache);
    let name = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> { __data_: c"x".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    ));
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let handler = DirectHandle::<DataHandler>::internal_new_T_674_f08ef(CreateDummyHandler());
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    StubCache::Set(
        stub_cache,
        name.internal_op_deref_const_6bcd5(),
        map.internal_op_deref_const_6bcd5(),
        Tagged_MaybeObject::internal_new_T_674_e6ea9::<DataHandler>(handler.internal_op_deref_const_6bcd5()),
    );
    let result = StubCache::Get(stub_cache, name.internal_op_deref_const_6bcd5(), map.internal_op_deref_const_6bcd5());
    let _cmp = CmpEQImpl_usize_usize(handler.internal_op_deref_const_6bcd5().base.base.ptr(), result.base.ptr());
    rt::check!(_cmp, V8_Fatal, c"(*handler).ptr() == result.ptr()");
}

pub static register_test_BasicStubCache: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BasicStubCache() {
    CcTest::ctor(
        register_test_BasicStubCache.p(),
        Some(TestBasicStubCache),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"BasicStubCache".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_BasicStubCache.p());
}

pub unsafe fn TestTryProbeStubCache() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    rt::local!(data, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(data, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _data = rt::guard(data);
    rt::local!(m, AccessorAssembler);
    AccessorAssembler::ctor(m, CodeAssemblerTester::state(data));
    let _m = rt::guard(m);
    rt::local!(stub_cache, StubCache);
    StubCache::ctor(stub_cache, isolate);
    StubCache::Clear(stub_cache);
    {
        let receiver = CodeAssembler::Parameter_JSObject(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99f31.p() }),
        );
        let name = CodeAssembler::Parameter_Name(
            &raw mut (*m).base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70143.p() }),
        );
        let expected_handler =
            CodeAssembler::UncheckedParameter::<MaybeObject>(&raw mut (*m).base.base_CodeAssembler, 3);
        rt::local!(passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(passed, &raw mut (*m).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(passed);
        rt::local!(failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(failed, &raw mut (*m).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(failed);
        rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
        TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
            var_handler,
            &raw mut (*m).base.base_CodeAssembler,
        );
        let _var_handler = rt::guard(var_handler);
        rt::local!(if_handler, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_handler, &raw mut (*m).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_handler = rt::guard(if_handler);
        rt::local!(if_miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_miss, &raw mut (*m).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_miss = rt::guard(if_miss);
        let receiver_map =
            CodeStubAssembler::LoadMap(m as *mut CodeStubAssembler, TNode::<HeapObject>::new_T::<JSObject>(receiver));
        AccessorAssembler::TryProbeStubCache(
            m,
            stub_cache,
            TNode::<JSAny>::new_T::<JSObject>(receiver),
            receiver_map,
            name,
            if_handler,
            var_handler,
            if_miss,
        );
        CodeStubAssembler::Bind(m as *mut CodeStubAssembler, if_handler);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_handler),
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(TypedCodeAssemblerVariable::<MaybeObject>::value(
                    var_handler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a480.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m as *mut CodeStubAssembler, if_miss);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                m as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<MaybeObject>(expected_handler),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*m).base.base_CodeAssembler,
                    0,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f618a.p() }),
            )),
            passed,
            failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(m as *mut CodeStubAssembler, passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(
                &raw mut (*m).base.base_CodeAssembler,
                true,
            )),
        );
        CodeStubAssembler::Bind(m as *mut CodeStubAssembler, failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Boolean>(CodeAssembler::BooleanConstant(
                &raw mut (*m).base.base_CodeAssembler,
                false,
            )),
        );
    }
    let code = DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(data));
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(ft, code, kNumParams);
    let _ft = rt::guard(ft);
    let mut names = vector_Handle_Name::new();
    let _names = rt::guard(&raw mut names);
    let mut receivers = vector_Handle_JSObject::new();
    let _receivers = rt::guard(&raw mut receivers);
    let mut handlers = vector_Handle_Object::new();
    let _handlers = rt::guard(&raw mut handlers);
    rt::local!(rand_gen, RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    let factory = Isolate::factory(isolate);
    // Generate some number of names.
    for _ in 0..StubCache::kPrimaryTableSize / 7 {
        let name: Handle<Name> = match RandomNumberGenerator::NextInt_i32(rand_gen, 3) {
            0 => {
                // Generate string.
                rt::local!(ss, stringstream);
                stringstream::ctor(ss);
                let _ss = rt::guard(ss);
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr(
                                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                c"s".as_ptr(),
                            ),
                            Some(hex),
                        ),
                        RandomNumberGenerator::NextInt_i32(rand_gen, Smi::kMaxValue) % StubCache::kPrimaryTableSize,
                    ),
                    Some(dec),
                );
                {
                    rt::temp!(t_1, basic_string<i8>);
                    stringstream::str__const(t_1.p(), ss);
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        factory,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()),
                        ),
                    ))
                }
            }
            1 => {
                // Generate number string.
                rt::local!(ss, stringstream);
                stringstream::ctor(ss);
                let _ss_2 = rt::guard(ss);
                ostream::op_shl_i32(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    RandomNumberGenerator::NextInt_i32(rand_gen, Smi::kMaxValue) % StubCache::kPrimaryTableSize,
                );
                {
                    rt::temp!(t_2, basic_string<i8>);
                    stringstream::str__const(t_2.p(), ss);
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        factory,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(t_2.live()),
                        ),
                    ))
                }
            }
            2 => {
                // Generate symbol.
                Handle::<Name>::new_T_172::<Symbol>(Factory::NewSymbol(factory, allocation_type::kOld))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        vector_Handle_Name::__Cr_push_back_T_7444b(&raw mut names, name);
    }
    // Generate some number of receiver maps and receivers.
    for _ in 0..StubCache::kSecondaryTableSize / 2 {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
        vector_Handle_JSObject::__Cr_push_back_T_780bf(
            &raw mut receivers,
            Factory::NewJSObjectFromMap(
                factory,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
    }
    // Generate some number of handlers.
    for _ in 0..30i32 {
        vector_Handle_Object::__Cr_push_back_T_780bf(
            &raw mut handlers,
            Handle::<Object>::new_T_172::<DataHandler>(CreateDummyHandler()),
        );
    }
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    // Populate {stub_cache}.
    let N = StubCache::kPrimaryTableSize + StubCache::kSecondaryTableSize;
    for _ in 0..N {
        let index = RandomNumberGenerator::NextInt(rand_gen);
        let name = DirectHandle::<Name>::internal_new_T_674_f08ef(*vector_Handle_Name::op_index(
            &raw mut names,
            rt::rem(index as usize, vector_Handle_Name::size(&raw const names)),
        ));
        let receiver = DirectHandle::<JSObject>::internal_new_T_674_f08ef(*vector_Handle_JSObject::op_index(
            &raw mut receivers,
            rt::rem(index as usize, vector_Handle_JSObject::size(&raw const receivers)),
        ));
        let handler = DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(
            &raw mut handlers,
            rt::rem(index as usize, vector_Handle_Object::size(&raw const handlers)),
        ));
        StubCache::Set(
            stub_cache,
            name.internal_op_deref_const_6bcd5(),
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(handler.internal_op_deref_const_1a7e3()),
        );
    }
    // Perform some queries.
    let mut queried_existing = false;
    let mut queried_non_existing = false;
    for _ in 0..N {
        let index = RandomNumberGenerator::NextInt(rand_gen);
        let name = *vector_Handle_Name::op_index(
            &raw mut names,
            rt::rem(index as usize, vector_Handle_Name::size(&raw const names)),
        );
        let receiver = *vector_Handle_JSObject::op_index(
            &raw mut receivers,
            rt::rem(index as usize, vector_Handle_JSObject::size(&raw const receivers)),
        );
        let handler = StubCache::Get(
            stub_cache,
            name.internal_op_deref_const_a21ff(),
            HeapObject::map(receiver.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        if handler.base.ptr() == kNullAddress {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            handler.base.GetHeapObjectOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSObject>(receiver),
            Handle::<Object>::new_T_172::<Name>(name),
            expected_handler,
        );
    }
    for _ in 0..N {
        let index1 = RandomNumberGenerator::NextInt(rand_gen);
        let index2 = RandomNumberGenerator::NextInt(rand_gen);
        let name = *vector_Handle_Name::op_index(
            &raw mut names,
            rt::rem(index1 as usize, vector_Handle_Name::size(&raw const names)),
        );
        let receiver = *vector_Handle_JSObject::op_index(
            &raw mut receivers,
            rt::rem(index2 as usize, vector_Handle_JSObject::size(&raw const receivers)),
        );
        let handler = StubCache::Get(
            stub_cache,
            name.internal_op_deref_const_a21ff(),
            HeapObject::map(receiver.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        if handler.base.ptr() == kNullAddress {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
            handler.base.GetHeapObjectOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            isolate,
        );
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            ft,
            Handle::<Object>::new_T_172::<JSObject>(receiver),
            Handle::<Object>::new_T_172::<Name>(name),
            expected_handler,
        );
    }
    // Ensure we performed both kind of queries.
    rt::check!(queried_existing && queried_non_existing, V8_Fatal, c"queried_existing && queried_non_existing");
}

pub static register_test_TryProbeStubCache: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TryProbeStubCache() {
    CcTest::ctor(
        register_test_TryProbeStubCache.p(),
        Some(TestTryProbeStubCache),
        c"../../test/cctest/test-accessor-assembler.cc".as_ptr(),
        c"TryProbeStubCache".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TryProbeStubCache.p());
}
