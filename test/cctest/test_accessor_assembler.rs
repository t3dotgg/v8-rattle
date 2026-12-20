// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-accessor-assembler.cc

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::ios::{dec, hex};
use crate::lib::source_location::source_location;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::copies::src::compiler::code_assembler::TypedCodeAssemblerVariable_MaybeObject;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{TNode_0ae0, TNode_HeapObject, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_Object};
use crate::src::common::globals::{JSParameterCount, allocation_type, branch_hint, new_js_object_type};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel};
use crate::src::copies::lib::__vector::vector::{vector_Handle_JSObject, vector_Handle_Object};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_JSObject, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, HandleScope,
    Handle_DataHandler, Handle_Map, Handle_Name, Handle_Object,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_AllocationSite, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::stub_cache::{StubCache, StubCache_Table};
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Union_Smi_Cell};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    __Cr_source_location___impl_value_0dd1c, __Cr_source_location___impl_value_2a480,
    __Cr_source_location___impl_value_70143, __Cr_source_location___impl_value_99f31,
    __Cr_source_location___impl_value_f618a, __Cr_source_location___impl_value_ff1f9,
};
use crate::test_::cctest::copies::src::base::logging::CmpEQImpl_Table_Table;
use crate::test_::cctest::copies::src::handles::handles::DirectHandle_DataHandler;
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use crate::test_::shared::copies::lib::__vector::vector::vector_Handle_Name;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref;

pub unsafe fn TestStubCacheOffsetCalculation(table: StubCache_Table) {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 2;
    let mut data = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut data, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _data = rt::guard(&raw mut data);
    let mut m = rt::room!(AccessorAssembler);
    AccessorAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut data));
    let _m = rt::guard(&raw mut m);
    let name = CodeAssembler::Parameter_Name(
        &raw mut m.base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0dd1c.p() }),
    );
    let map = CodeAssembler::Parameter_Map(
        &raw mut m.base.base_CodeAssembler,
        2,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff1f9.p() }),
    );
    let primary_offset = AccessorAssembler::StubCachePrimaryOffsetForTesting(&raw mut m, name, map);
    let mut result = TNode_IntPtrT::new();
    if table as i32 == StubCache::kPrimary as i32 {
        result = primary_offset;
    } else {
        let _cmp = CmpEQImpl_Table_Table(StubCache::kSecondary, table);
        rt::check!(_cmp, V8_Fatal, c"StubCache::kSecondary == table");
        result = AccessorAssembler::StubCacheSecondaryOffsetForTesting(&raw mut m, name, map);
    }
    CodeAssembler::Return_TNode_Object(
        &raw mut m.base.base_CodeAssembler,
        TNode_Object::new_Smi(CodeStubAssembler::SmiTag(&raw mut m.base, result)),
    );
    let code = DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut data));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(&raw mut ft, code, kNumParams);
    let _ft = rt::guard(&raw mut ft);
    let factory = Isolate::factory(isolate);
    let mut names: [Handle_Name; 10] = [
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"a".as_ptr(), __size_: 1 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bb".as_ptr(), __size_: 2 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"ccc".as_ptr(), __size_: 3 },
        )),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"dddd".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"eeeee".as_ptr(), __size_: 5 },
        )),
        Handle_Name::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"name".as_ptr(), __size_: 4 },
        )),
        Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld)),
        Handle_Name::new_Symbol(Factory::NewPrivateSymbol(factory, allocation_type::kOld)),
    ];
    let mut maps: [Handle_Map; 10] = [
        FactoryBase_Factory::cell_map(factory as *mut FactoryBase_Factory),
        Map::Create(isolate, 0),
        FactoryBase_Factory::meta_map(factory as *mut FactoryBase_Factory),
        FactoryBase_Factory::instruction_stream_map(factory as *mut FactoryBase_Factory),
        Map::Create(isolate, 0),
        FactoryBase_Factory::hash_table_map(factory as *mut FactoryBase_Factory),
        FactoryBase_Factory::symbol_map(factory as *mut FactoryBase_Factory),
        FactoryBase_Factory::seq_two_byte_string_map(factory as *mut FactoryBase_Factory),
        Map::Create(isolate, 0),
        FactoryBase_Factory::sloppy_arguments_elements_map(factory as *mut FactoryBase_Factory),
    ];
    let mut name_index: usize = 0;
    while name_index < size_of::<[i8; 10]>() {
        let name = *(&raw mut names as *mut Handle_Name).add(name_index);
        let mut map_index: usize = 0;
        while map_index < size_of::<[i8; 10]>() {
            let map = *(&raw mut maps as *mut Handle_Map).add(map_index);
            let mut expected_result: i32 = 0;
            let primary_offset = StubCache::PrimaryOffsetForTesting(name.op_deref(), map.op_deref());
            if table as i32 == StubCache::kPrimary as i32 {
                expected_result = primary_offset;
            } else {
                expected_result = StubCache::SecondaryOffsetForTesting(name.op_deref(), map.op_deref());
            }
            let mut result = DirectHandle_Object::new_Object(
                FunctionTester::Call_Handle_Name_Handle_Map(&raw mut ft, name, map).ToHandleChecked(),
            );
            let expected = Smi::FromInt(expected_result & Smi::kMaxValue);
            let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
                expected,
                Cast_Smi_Object_Tagged(result.op_deref(), SourceLocation::CurrentIfDebug()),
            );
            rt::check!(_cmp, V8_Fatal, c"expected == Cast<Smi>(*result)");
            map_index = map_index.wrapping_add(1);
        }
        name_index = name_index.wrapping_add(1);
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
    rt::at_exit(register_test_StubCachePrimaryOffset.p());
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
    rt::at_exit(register_test_StubCacheSecondaryOffset.p());
}

// Here we create a dummy handler object. With pointer compression, it is
// important that this lives in the regular cage (not the code cage), as
// we will store such objects to the StubCache which expects it to be so.
pub unsafe fn CreateDummyHandler() -> Handle_DataHandler {
    let isolate = CcTest::InitIsolateOnce();
    let result = Handle_DataHandler::new_LoadHandler(Factory::NewLoadHandler(
        Isolate::factory(isolate),
        1,
        allocation_type::kOld,
    ));
    DataHandler::set_smi_handler(result.op_arrow().op_arrow(), Smi::zero());
    DataHandler::set_validity_cell(
        result.op_arrow().op_arrow(),
        Tagged_Union_Smi_Cell::new_Smi(Smi::zero()),
        UPDATE_WRITE_BARRIER,
    );
    DataHandler::set_data1(
        result.op_arrow().op_arrow(),
        Tagged_MaybeObject::new_Smi(Smi::zero()),
        UPDATE_WRITE_BARRIER,
    );
    result
}

pub unsafe fn TestBasicStubCache() {
    let isolate = CcTest::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::large!(stub_cache, StubCache);
    StubCache::ctor(stub_cache, isolate);
    StubCache::Clear(stub_cache);
    let name = DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"x".as_ptr(), __size_: 1 },
    ));
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let handler = DirectHandle_DataHandler::new_DataHandler(CreateDummyHandler());
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    StubCache::Set(
        stub_cache,
        name.op_deref(),
        map.op_deref(),
        Tagged_MaybeObject::new_DataHandler(handler.op_deref()),
    );
    let result = StubCache::Get(stub_cache, name.op_deref(), map.op_deref());
    let _cmp = CmpEQImpl_usize_usize(handler.op_deref().base.base.ptr(), result.base.ptr());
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
    rt::at_exit(register_test_BasicStubCache.p());
}

pub unsafe fn TestTryProbeStubCache() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 3;
    let mut data = rt::room!(CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(&raw mut data, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _data = rt::guard(&raw mut data);
    let mut m = rt::room!(AccessorAssembler);
    AccessorAssembler::ctor(&raw mut m, CodeAssemblerTester::state(&raw mut data));
    let _m = rt::guard(&raw mut m);
    rt::large!(stub_cache, StubCache);
    StubCache::ctor(stub_cache, isolate);
    StubCache::Clear(stub_cache);
    {
        let receiver = CodeAssembler::Parameter_JSObject(
            &raw mut m.base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99f31.p() }),
        );
        let mut name = CodeAssembler::Parameter_Name(
            &raw mut m.base.base_CodeAssembler,
            2,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_70143.p() }),
        );
        let expected_handler = CodeAssembler::UncheckedParameter_MaybeObject(&raw mut m.base.base_CodeAssembler, 3);
        let mut passed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut passed, &raw mut m.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _passed = rt::guard(&raw mut passed);
        let mut failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut failed, &raw mut m.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _failed = rt::guard(&raw mut failed);
        let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
        TypedCodeAssemblerVariable_MaybeObject::ctor(&raw mut var_handler, &raw mut m.base.base_CodeAssembler);
        let _var_handler = rt::guard(&raw mut var_handler);
        let mut if_handler = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_handler,
            &raw mut m.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_handler = rt::guard(&raw mut if_handler);
        let mut if_miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_miss,
            &raw mut m.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_miss = rt::guard(&raw mut if_miss);
        let receiver_map = CodeStubAssembler::LoadMap(&raw mut m.base, TNode_HeapObject::new_JSObject(receiver));
        AccessorAssembler::TryProbeStubCache(
            &raw mut m,
            stub_cache,
            TNode_JSAny::new_JSObject(receiver),
            receiver_map,
            name,
            &raw mut if_handler,
            &raw mut var_handler,
            &raw mut if_miss,
        );
        CodeStubAssembler::Bind(&raw mut m.base, &raw mut if_handler);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m.base,
                TNode_0ae0::new_MaybeObject(expected_handler),
                TNode_0ae0::new_MaybeObject(TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2a480.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m.base, &raw mut if_miss);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut m.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut m.base,
                TNode_0ae0::new_MaybeObject(expected_handler),
                TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(&raw mut m.base.base_CodeAssembler, 0)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f618a.p() }),
            )),
            &raw mut passed,
            &raw mut failed,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut m.base, &raw mut passed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base.base_CodeAssembler, true)),
        );
        CodeStubAssembler::Bind(&raw mut m.base, &raw mut failed);
        CodeAssembler::Return_TNode_Object(
            &raw mut m.base.base_CodeAssembler,
            TNode_Object::new_Boolean(CodeAssembler::BooleanConstant(&raw mut m.base.base_CodeAssembler, false)),
        );
    }
    let code = DirectHandle_Code::new_Code(CodeAssemblerTester::GenerateCode(&raw mut data));
    let mut ft = rt::room!(FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(&raw mut ft, code, kNumParams);
    let _ft = rt::guard(&raw mut ft);
    let mut names = vector_Handle_Name::new();
    let _names = rt::guard(&raw mut names);
    let mut receivers = vector_Handle_JSObject::new();
    let _receivers = rt::guard(&raw mut receivers);
    let mut handlers = vector_Handle_Object::new();
    let _handlers = rt::guard(&raw mut handlers);
    let mut rand_gen = rt::room!(RandomNumberGenerator);
    RandomNumberGenerator::ctor_isize(&raw mut rand_gen, (*v8_flags.p()).random_seed.to_i32() as isize);
    let factory = Isolate::factory(isolate);
    // Generate some number of names.
    for _ in 0..StubCache::kPrimaryTableSize / 7 {
        let mut name = Handle_Name::new();
        match RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, 3) {
            0 => {
                // Generate string.
                rt::large!(ss, stringstream);
                stringstream::ctor(ss);
                let _ss = rt::guard(ss);
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, c"s".as_ptr()),
                            Some(hex),
                        ),
                        RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, Smi::kMaxValue)
                            % StubCache::kPrimaryTableSize,
                    ),
                    Some(dec),
                );
                {
                    rt::temp!(t_1, string);
                    stringstream::str__const(t_1.p(), ss);
                    name = Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        factory,
                        string_view::__Cr_new_i8_ptr_1bb49(string::c_str(t_1.live())),
                    ));
                }
            }
            1 => {
                // Generate number string.
                rt::large!(ss, stringstream);
                stringstream::ctor(ss);
                let _ss_2 = rt::guard(ss);
                ostream::op_shl_i32(
                    (ss as *mut u8).add(16) as *mut ostream,
                    RandomNumberGenerator::NextInt_i32(&raw mut rand_gen, Smi::kMaxValue)
                        % StubCache::kPrimaryTableSize,
                );
                {
                    rt::temp!(t_2, string);
                    stringstream::str__const(t_2.p(), ss);
                    name = Handle_Name::new_String_(Factory::InternalizeUtf8String(
                        factory,
                        string_view::__Cr_new_i8_ptr_1bb49(string::c_str(t_2.live())),
                    ));
                }
            }
            2 => {
                // Generate symbol.
                name = Handle_Name::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        vector_Handle_Name::__Cr_push_back_Handle_Name_ref_937fe(&raw mut names, &raw const name);
    }
    // Generate some number of receiver maps and receivers.
    for _ in 0..StubCache::kSecondaryTableSize / 2 {
        let map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        vector_Handle_JSObject::__Cr_push_back_Handle_JSObject_ref_b1333(
            &raw mut receivers,
            &mut Factory::NewJSObjectFromMap(
                factory,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
    }
    // Generate some number of handlers.
    for _ in 0..30i32 {
        vector_Handle_Object::push_back(&raw mut handlers, &mut Handle_Object::new_DataHandler(CreateDummyHandler()));
    }
    // Ensure that GC does not happen because from now on we are going to fill our
    // own stub cache instance with raw values.
    // Populate {stub_cache}.
    let N: i32 = StubCache::kPrimaryTableSize + StubCache::kSecondaryTableSize;
    for _ in 0..N {
        let index = RandomNumberGenerator::NextInt(&raw mut rand_gen);
        let mut name = DirectHandle_Name::new_Name(*vector_Handle_Name::op_index(
            &raw mut names,
            rt::rem(index as usize, vector_Handle_Name::size(&raw const names)),
        ));
        let receiver = DirectHandle_JSObject::new_JSObject(*vector_Handle_JSObject::op_index(
            &raw mut receivers,
            rt::rem(index as usize, vector_Handle_JSObject::size(&raw const receivers)),
        ));
        let handler = DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(
            &raw mut handlers,
            rt::rem(index as usize, vector_Handle_Object::size(&raw const handlers)),
        ));
        StubCache::Set(
            stub_cache,
            name.op_deref(),
            HeapObject::map(&raw const (*receiver.op_arrow().op_arrow().op_arrow()).base.base),
            Tagged_MaybeObject::new_Object(handler.op_deref()),
        );
    }
    // Perform some queries.
    let mut queried_existing: bool = false;
    let mut queried_non_existing: bool = false;
    for _ in 0..N {
        let index = RandomNumberGenerator::NextInt(&raw mut rand_gen);
        let mut name = *vector_Handle_Name::op_index(
            &raw mut names,
            rt::rem(index as usize, vector_Handle_Name::size(&raw const names)),
        );
        let receiver = *vector_Handle_JSObject::op_index(
            &raw mut receivers,
            rt::rem(index as usize, vector_Handle_JSObject::size(&raw const receivers)),
        );
        let handler = StubCache::Get(
            stub_cache,
            name.op_deref(),
            HeapObject::map(&raw const (*receiver.op_arrow().op_arrow()).base.base),
        );
        if handler.base.ptr() == kNullAddress {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle_Object::new_Tagged_Object_Isolate_ptr(handler.base.GetHeapObjectOrSmi(), isolate);
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSObject(receiver),
            Handle_Object::new_Name(name),
            expected_handler,
        );
    }
    for _ in 0..N {
        let index1 = RandomNumberGenerator::NextInt(&raw mut rand_gen);
        let index2 = RandomNumberGenerator::NextInt(&raw mut rand_gen);
        let mut name = *vector_Handle_Name::op_index(
            &raw mut names,
            rt::rem(index1 as usize, vector_Handle_Name::size(&raw const names)),
        );
        let receiver = *vector_Handle_JSObject::op_index(
            &raw mut receivers,
            rt::rem(index2 as usize, vector_Handle_JSObject::size(&raw const receivers)),
        );
        let handler = StubCache::Get(
            stub_cache,
            name.op_deref(),
            HeapObject::map(&raw const (*receiver.op_arrow().op_arrow()).base.base),
        );
        if handler.base.ptr() == kNullAddress {
            queried_non_existing = true;
        } else {
            queried_existing = true;
        }
        let expected_handler = Handle_Object::new_Tagged_Object_Isolate_ptr(handler.base.GetHeapObjectOrSmi(), isolate);
        FunctionTester::CheckTrue_Handle_Object_Handle_Object_Handle_Object(
            &raw mut ft,
            Handle_Object::new_JSObject(receiver),
            Handle_Object::new_Name(name),
            expected_handler,
        );
    }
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
    rt::at_exit(register_test_TryProbeStubCache.p());
}
