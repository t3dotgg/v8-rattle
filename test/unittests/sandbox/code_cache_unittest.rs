// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/code-cache-unittest.cc

use crate::include::v8_container::Map;
use crate::include::v8_internal::{Internals, MB};
use crate::include::v8_local_handle::{
    Local_Data, Local_Map, Local_Name, Local_Object, Local_String_, Local_UnboundScript, Local_Value,
    MaybeLocal_String_, MaybeLocal_UnboundScript,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Integer, String_, String__ExternalOneByteStringResource};
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitField_CodeKind_0_4;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::Use;
use crate::src::base::memory::{ReadLittleEndianValue_u32, WriteLittleEndianValue_u32};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::{VectorOf_vector_u8_ref, Vector_const_u8};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{allocation_type, kMaxUInt8, kPointerAlignment, kRelaxedStore, kTaggedSize};
use crate::src::copies::base::logging::{CmpEQImpl_InstanceType_InstanceType, CmpGEImpl_i32_i32};
use crate::src::copies::base::macros::IsAligned_usize_isize;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_u8_ptr, op_eq___wrap_iter_u8_ptr_ref};
use crate::src::copies::lib::__memory::unique_ptr::{unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask};
use crate::src::copies::lib::__vector::vector::{vector_u8, vector_vector_u8};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_Map, DirectHandle_String_, Handle_HeapObject, Handle_SharedFunctionInfo, handle_HeapObject,
    indirect_handle_SharedFunctionInfo,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::parked_scope::ParkingThread;
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, Cast_Script_HeapObject_Tagged};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::{HeapObject, IsSeqOneByteString_Tagged_HeapObject};
use crate::src::objects::instance_type::{JS_MAP_TYPE, MAP_TYPE, NAME_DICTIONARY_TYPE};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::ExternalOneByteString;
use crate::src::objects::tagged::{Tagged_Map, Tagged_Object};
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, root_index};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::code_serializer::{CodeSerializer, SerializedCodeData};
use crate::src::snapshot::references::{SnapshotSpace, snapshot_space};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_Bytecode,
    SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace,
};
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::snapshot_utils::Checksum;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__algorithm::copy::copy_50be;
use crate::test_::unittests::copies::lib::__algorithm::search::search_b35c;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_664a_712_7664a, __Cr_make_unique_e6c9_712_6e6c9, __Cr_unique_ptr_53fd_e52a46f4ba2253fd,
    __Cr_unique_ptr_ba9f_7ba9f, __Cr_unique_ptr_e90c_0e90c, make_unique_01a4, make_unique_0a0f, make_unique_347b,
    make_unique_4ca9, make_unique_7168, make_unique_7462, make_unique_839c, make_unique_85d9, make_unique_877b,
    make_unique_9661, make_unique_CachedData_8da1, make_unique_d346, make_unique_fa9e, make_unique_fdf4, op_eq_3f0d,
    unique_ptr_0b13, unique_ptr_1349, unique_ptr_1b98, unique_ptr_3760, unique_ptr_3a65, unique_ptr_68a9,
    unique_ptr_6af0, unique_ptr_7991, unique_ptr_DeathTest, unique_ptr_bd14, unique_ptr_ef40, unique_ptr_f481,
    unique_ptr_f7c0,
};
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_SnapshotSpace;
use crate::test_::unittests::copies::src::objects::casting::Cast_HeapObject_JSMap_Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CodeCacheTrustedSectionTest, GetTypeId_CodeCacheUntrustedSectionTest,
    SuiteApiResolver_CodeCacheTrustedSectionTest, SuiteApiResolver_CodeCacheUntrustedSectionTest,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{StaticOneByteResource, TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub static kSource: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"function f() { return 42; }; f();"));

pub unsafe fn SetHeaderValue(data: *mut vector_u8, offset: u32, value: u32) {
    WriteLittleEndianValue_u32(vector_u8::data(data).offset(offset as isize) as usize, value);
}

pub unsafe fn UntrustedSectionOffset(data: *const vector_u8) -> u32 {
    SerializedCodeData::kHeaderSize.wrapping_add(ReadLittleEndianValue_u32(
        vector_u8::data_const(data).offset(SerializedData::kTrustedPayloadLengthOffset as isize) as usize,
    ))
}

// Updates the payload length and the checksum after changing the payload.
pub unsafe fn UpdateHeader(data: *mut vector_u8) {
    let payload: Vector_const_u8 =
        VectorOf_vector_u8_ref(data).SubVectorFrom(SerializedCodeData::kHeaderSize as usize).to_Vector_const_u8_u8();
    SetHeaderValue(data, SerializedData::kPayloadLengthOffset, payload.size() as u32);
    SetHeaderValue(data, SerializedCodeData::kChecksumOffset, Checksum(payload));
}

// Returns a BytecodeWrapper that refers to the trusted export at |index|, as
// the serializer encodes it.
pub unsafe fn BytecodeWrapperWithExport(ret: *mut vector_u8, index: u32) {
    let mut object = SnapshotByteSink::new();
    let _object = rt::guard(&raw mut object);
    SnapshotByteSink::Put(
        &raw mut object,
        SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode(snapshot_space::kOld),
        rt::EMPTY.as_ptr(),
    );
    SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
    SnapshotByteSink::PutUint30(&raw mut object, root_index::kBytecodeWrapperMap as u32, rt::EMPTY.as_ptr());
    SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kTrustedPointerPrefix, rt::EMPTY.as_ptr());
    SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kTrustedExportRef, rt::EMPTY.as_ptr());
    SnapshotByteSink::PutUint30(&raw mut object, index, rt::EMPTY.as_ptr());
    vector_u8::ctor_vector_u8_ref(ret, SnapshotByteSink::data(&raw const object));
}

// Corrupted in-sandbox objects must not make the code serializer put arbitrary
// trusted objects or external pointers into the trusted section.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest {
    pub base: TestWithContext,
    pub sfi_: Handle_SharedFunctionInfo,
    pub name_: Handle_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_vtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub SetUp: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub TearDown: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub TestBody: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub Setup: unsafe fn(*mut CodeCacheTrustedSectionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheTrustedSectionTest_VTABLE: rt::Const<(rt::VTable<CodeCacheTrustedSectionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeCacheTrustedSectionTest_vtable {
            destroy: CodeCacheTrustedSectionTest::dtor,
            delete: |p0| unsafe {
                CodeCacheTrustedSectionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeCacheTrustedSectionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const CodeCacheTrustedSectionTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).sfi_ = Handle_SharedFunctionInfo::new();
        (*this).name_ = Handle_HeapObject::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }

    // Compiles kSource. The script name is an in-sandbox object that the code
    // serializer visits.
    #[inline]
    pub unsafe fn Compile(this: *mut Self) {
        let mut origin = rt::room!(ScriptOrigin);
        {
            rt::temp!(t_1, string);
            string::ctor_0_usize(t_1.p(), 256, b'n' as i8, rt::zeroed!(allocator_i8));
            ScriptOrigin::ctor(
                &raw mut origin,
                Local_Value::new_String_(v8_TestWithIsolate::NewString(
                    this as *mut v8_TestWithIsolate,
                    string::c_str(t_1.live()),
                )),
                0,
                0,
                false,
                -1,
                Local_Value::new(),
                false,
                false,
                false,
                Local_Data::new(),
            );
        }
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, kSource.p() as *const i8),
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        (*this).sfi_ = indirect_handle_SharedFunctionInfo(
            Utils::OpenDirectHandle_UnboundScript_ptr(
                Local_UnboundScript::op_deref(&MaybeLocal_UnboundScript::ToLocalChecked(
                    &mut ScriptCompiler::CompileUnboundScript(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        &raw mut source,
                        ScriptCompiler::kNoCompileOptions,
                        ScriptCompiler::kNoCacheNoReason,
                    ),
                )),
                false,
            ),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        (*this).name_ = handle_HeapObject(
            Cast_HeapObject_Object_Tagged(
                Script::name(
                    Cast_Script_HeapObject_Tagged(
                        SharedFunctionInfo::script((*this).sfi_.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn Serialize(this: *mut Self) -> *mut ScriptCompiler_CachedData {
        CodeSerializer::Serialize(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate), (*this).sfi_)
    }

    // Serializes with the script name disguised as an object with |map|.
    #[inline]
    pub unsafe fn SerializeWithNameMap(this: *mut Self, map: Tagged_Map) -> *mut ScriptCompiler_CachedData {
        HeapObject::set_map_word((*this).name_.op_arrow().op_arrow(), map, kRelaxedStore);
        Self::Serialize(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test {
    pub base: CodeCacheTrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test),
    pub SetUp: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test),
    pub TearDown: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test),
    pub TestBody: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_vtable {
        destroy: CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheTrustedSectionTest::ctor(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::Compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ name_->WriteField<uint32_t>( Code::kFlagsOffset, Code::KindField::encode(CodeKind::BASELINE)); SerializeWithNameMap(ReadOnlyRoots(i_isolate()).code_map()); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"OutsideSandbox".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 133, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                HeapObject::WriteField_u32(
                                    (*this).base.name_.op_arrow().op_arrow(),
                                    Code::kFlagsOffset as usize,
                                    BitField_CodeKind_0_4::encode(code_kind::BASELINE),
                                );
                                CodeCacheTrustedSectionTest::SerializeWithNameMap(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    Tagged_Map::new_ReadOnly_Map(
                                        ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(
                                            this as *const v8_TestWithIsolate,
                                        ))
                                        .code_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        133,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_test_info_() {
    *CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd14);
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InSandboxBaselineCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                125,
            ),
            unique_ptr_bd14::release({
                *t_4.p() = make_unique_4ca9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test {
    pub base: CodeCacheTrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test),
    pub SetUp: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test),
    pub TearDown: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test),
    pub TestBody: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_vtable {
        destroy: CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheTrustedSectionTest::ctor(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::Compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ name_->WriteField<uint32_t>(Code::kFlagsOffset, Code::KindField::encode(CodeKind::BUILTIN)); SerializeWithNameMap(ReadOnlyRoots(i_isolate()).code_map()); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"OutsideSandbox".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 144, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                HeapObject::WriteField_u32(
                                    (*this).base.name_.op_arrow().op_arrow(),
                                    Code::kFlagsOffset as usize,
                                    BitField_CodeKind_0_4::encode(code_kind::BUILTIN),
                                );
                                CodeCacheTrustedSectionTest::SerializeWithNameMap(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    Tagged_Map::new_ReadOnly_Map(
                                        ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(
                                            this as *const v8_TestWithIsolate,
                                        ))
                                        .code_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        144,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_test_info_() {
    *CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3760);
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InSandboxBuiltinCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_3760::release({
                *t_4.p() = make_unique_01a4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test {
    pub base: CodeCacheTrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test),
    pub SetUp: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test),
    pub TearDown: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test),
    pub TestBody: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_vtable {
        destroy: CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheTrustedSectionTest::ctor(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut flag_scope = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut flag_scope, &raw mut (*v8_flags.p()).interpreted_frames_native_stack, true);
        let _flag_scope = rt::guard(&raw mut flag_scope);
        CodeCacheTrustedSectionTest::Compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"SerializeWithNameMap(ReadOnlyRoots(i_isolate()).interpreter_data_map())".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"OutsideSandbox".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        152,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheTrustedSectionTest::SerializeWithNameMap(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    Tagged_Map::new_ReadOnly_Map(
                                        ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(
                                            this as *const v8_TestWithIsolate,
                                        ))
                                        .interpreter_data_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        152,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_test_info_() {
    *CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_53fd_e52a46f4ba2253fd);
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InSandboxInterpreterData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                147,
            ),
            __Cr_unique_ptr_53fd_e52a46f4ba2253fd::release({
                *t_4.p() = make_unique_fa9e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test {
    pub base: CodeCacheTrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test),
    pub SetUp: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test),
    pub TearDown: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test),
    pub TestBody: unsafe fn(*mut CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_vtable {
        destroy: CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheTrustedSectionTest::ctor(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::Compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"SerializeWithNameMap(ReadOnlyRoots(i_isolate()).bytecode_array_map())".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"OutsideSandbox".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        159,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheTrustedSectionTest::SerializeWithNameMap(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    Tagged_Map::new_ReadOnly_Map(
                                        ReadOnlyRoots::new_Isolate_ptr(v8_TestWithIsolate::i_isolate(
                                            this as *const v8_TestWithIsolate,
                                        ))
                                        .bytecode_array_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        159,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_test_info_() {
    *CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef40);
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InSandboxExposedTrustedObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_ef40::release({
                *t_4.p() = make_unique_d346();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test {
    pub base: CodeCacheTrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test),
    pub SetUp: unsafe fn(*mut CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test),
    pub TearDown: unsafe fn(*mut CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test),
    pub TestBody: unsafe fn(*mut CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_vtable {
        destroy: CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheTrustedSectionTest::ctor(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::Compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ Cast<Script>(sfi_->script()) ->set_name(*i_isolate()->factory()->NewForeign<kGenericForeignTag>( ExternalReference::isolate_address(i_isolate()).address())); Serialize(); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"kSerializableExternalPointerTags".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 173, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                Script::set_name(
                                    Cast_Script_HeapObject_Tagged(
                                        SharedFunctionInfo::script((*this).base.sfi_.op_arrow().op_arrow()),
                                        SourceLocation::CurrentIfDebug(),
                                    )
                                    .op_arrow(),
                                    Tagged_Object::new_TaggedImpl_1_usize(
                                        Factory::NewForeign_77(
                                            Isolate::factory(v8_TestWithIsolate::i_isolate(
                                                this as *const v8_TestWithIsolate,
                                            )),
                                            ExternalReference::address(
                                                &ExternalReference::isolate_address_Isolate_ptr(
                                                    v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
                                                ),
                                            ),
                                            allocation_type::kYoung,
                                        )
                                        .op_deref()
                                        .base
                                        .base,
                                    ),
                                    UPDATE_WRITE_BARRIER,
                                );
                                CodeCacheTrustedSectionTest::Serialize(this as *mut CodeCacheTrustedSectionTest);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        173,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_test_info_() {
    *CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1349);
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonSerializableExternalPointerTag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver_CodeCacheTrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_1349::release({
                *t_4.p() = make_unique_85d9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

// Out-of-bounds indices into the deserializer's vectors are caught by the
// libc++ hardening, which crashes without a message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub Setup: unsafe fn(*mut CodeCacheUntrustedSectionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_VTABLE: rt::Const<(rt::VTable<CodeCacheUntrustedSectionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeCacheUntrustedSectionTest_vtable {
            destroy: CodeCacheUntrustedSectionTest::dtor,
            delete: |p0| unsafe {
                CodeCacheUntrustedSectionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CodeCacheUntrustedSectionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }

    #[inline]
    pub unsafe fn ProduceCodeCache(ret: *mut vector_u8, this: *mut Self) {
        CompilationCache::DisableScriptAndEval(Isolate::compilation_cache(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        )));
        let mut source = ScriptCompiler_Source::new(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, kSource.p() as *const i8),
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let mut cache =
            unique_ptr_CachedData::new_default_delete_CachedData_0_CachedData_ptr(ScriptCompiler::CreateCodeCache(
                MaybeLocal_UnboundScript::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
                    v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                    &raw mut source,
                    ScriptCompiler::kNoCompileOptions,
                    ScriptCompiler::kNoCacheNoReason,
                )),
            ));
        let _cache = rt::guard(&raw mut cache);
        vector_u8::ctor_const_u8_ptr_0(
            ret,
            (*cache.op_arrow()).data,
            (*cache.op_arrow()).data.offset((*cache.op_arrow()).length as isize),
        );
    }

    // Returns a code cache for kSource whose untrusted section is replaced by
    // |root|.
    #[inline]
    pub unsafe fn MakeCodeCache(ret: *mut vector_u8, this: *mut Self, root: *const SnapshotByteSink) {
        Self::ProduceCodeCache(ret, this);
        let _data = rt::guard(ret);
        vector_u8::resize(ret, UntrustedSectionOffset(ret) as usize);
        vector_u8::insert___wrap_iter_const_u8_ptr_0(
            ret,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
            vector_u8::begin_const(SnapshotByteSink::data(root)),
            vector_u8::end_const(SnapshotByteSink::data(root)),
        );
        // End of the root's deferred objects and of the untrusted section.
        vector_u8::insert_usize(
            ret,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
            2,
            &SerializerDeserializer::kSynchronize,
        );
        // Padding as added by Serializer::Pad.
        vector_u8::insert_usize(
            ret,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
            3,
            &SerializerDeserializer::kNop,
        );
        while !IsAligned_usize_isize(vector_u8::size(ret), kPointerAlignment) {
            vector_u8::__Cr_push_back_u8_ref_069f1(ret, &mut SerializerDeserializer::kNop);
        }
        UpdateHeader(ret);
        _data.forget();
    }

    #[inline]
    pub unsafe fn Consume(this: *mut Self, data: *const vector_u8) {
        let mut source = ScriptCompiler_Source::new(
            v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, kSource.p() as *const i8),
            {
                let p_1 = rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
                ScriptCompiler_CachedData::ctor(
                    p_1,
                    vector_u8::data_const(data),
                    vector_u8::size(data) as i32,
                    ScriptCompiler_CachedData::BufferNotOwned,
                );
                p_1
            },
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new_MaybeLocal_UnboundScript(&mut ScriptCompiler::CompileUnboundScript(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ))];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut untrusted = SnapshotByteSink::new();
        let _untrusted = rt::guard(&raw mut untrusted);
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, RootsTable::kEntriesCount as u32, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::MakeCodeCache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"kEntriesCount".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        222,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        222,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a65);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RootIndexOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                216,
            ),
            unique_ptr_3a65::release({
                *t_4.p() = make_unique_fdf4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // kSource has no external references.
        let mut untrusted = SnapshotByteSink::new();
        let _untrusted = rt::guard(&raw mut untrusted);
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kTrustedExternalRef, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, 0, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::MakeCodeCache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        231,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        231,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f481);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExternalReferenceIndexOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_f481::release({
                *t_4.p() = make_unique_839c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut untrusted = SnapshotByteSink::new();
        let _untrusted = rt::guard(&raw mut untrusted);
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kOffHeapBackingStore, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint32(&raw mut untrusted, 1024, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::MakeCodeCache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"byte_length".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        240,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        240,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e90c_0e90c);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BackingStoreLongerThanSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_e90c_0e90c::release({
                *t_4.p() = make_unique_7168();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::ProduceCodeCache(&raw mut cache, this as *mut CodeCacheUntrustedSectionTest);
        let _cache = rt::guard(&raw mut cache);
        // The wrapper of the top-level bytecode, which is export 0.
        let mut wrapper = rt::room!(vector_u8);
        BytecodeWrapperWithExport(&raw mut wrapper, 0);
        let _wrapper = rt::guard(&raw mut wrapper);
        let it = search_b35c(
            vector_u8::begin(&raw mut cache).op_add(UntrustedSectionOffset(&raw const cache) as isize),
            vector_u8::end(&raw mut cache),
            vector_u8::begin(&raw mut wrapper),
            vector_u8::end(&raw mut wrapper),
        );
        let a_2 = vector_u8::end(&raw mut cache);
        rt::check!(!op_eq___wrap_iter_u8_ptr_ref(it, a_2), V8_Fatal, c"it != cache.end()");
        // Out of bounds, and encoded in one byte like 0.
        let mut out_of_bounds = rt::room!(vector_u8);
        BytecodeWrapperWithExport(&raw mut out_of_bounds, 63);
        let _out_of_bounds = rt::guard(&raw mut out_of_bounds);
        let _cmp =
            CmpEQImpl_usize_usize(vector_u8::size(&raw const out_of_bounds), vector_u8::size(&raw const wrapper));
        rt::check!(_cmp, V8_Fatal, c"out_of_bounds.size() == wrapper.size()");
        copy_50be(vector_u8::begin(&raw mut out_of_bounds), vector_u8::end(&raw mut out_of_bounds), it);
        UpdateHeader(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_3, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_3.p(), rt::EMPTY.as_ptr());
                            t_3.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        255,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        255,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7991);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrustedExportIndexOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_7991::release({
                *t_4.p() = make_unique_347b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut untrusted = SnapshotByteSink::new();
        let _untrusted = rt::guard(&raw mut untrusted);
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kUntrustedRef, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, 0, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::MakeCodeCache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        265,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        265,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_68a9);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UntrustedRefInUntrustedSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                260,
            ),
            unique_ptr_68a9::release({
                *t_4.p() = __Cr_make_unique_e6c9_712_6e6c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_DisallowedSpaces_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_DisallowedSpaces_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_DisallowedSpaces_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_DisallowedSpaces_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_DisallowedSpaces_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_DisallowedSpaces_Test),
    pub Setup:
        unsafe fn(*mut CodeCacheUntrustedSectionTest_DisallowedSpaces_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_DisallowedSpaces_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_DisallowedSpaces_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_DisallowedSpaces_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_DisallowedSpaces_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut caches = vector_vector_u8::new();
        let _caches = rt::guard(&raw mut caches);
        {
            let mut t_1 = rt::room!([SnapshotSpace; 2]);
            *(&raw mut t_1 as *mut SnapshotSpace) = snapshot_space::kTrusted;
            *(&raw mut t_1 as *mut SnapshotSpace).add(1) = snapshot_space::kCode;
            let range_1 = initializer_list_SnapshotSpace { __begin_: &raw mut t_1 as *const SnapshotSpace, __size_: 2 };
            for space in rt::values(range_1.begin(), range_1.end()) {
                let mut object = SnapshotByteSink::new();
                let _object = rt::guard(&raw mut object);
                SnapshotByteSink::Put(
                    &raw mut object,
                    SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode(space),
                    rt::EMPTY.as_ptr(),
                );
                SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
                SnapshotByteSink::PutUint30(&raw mut object, root_index::kFixedArrayMap as u32, rt::EMPTY.as_ptr());
                SnapshotByteSink::PutUint30(&raw mut object, 2, rt::EMPTY.as_ptr());
                {
                    rt::temp!(t_2, vector_u8);
                    CodeCacheUntrustedSectionTest::MakeCodeCache(
                        t_2.p(),
                        this as *mut CodeCacheUntrustedSectionTest,
                        &raw const object,
                    );
                    vector_vector_u8::push_back(&raw mut caches, t_2.live());
                }
            }
        }
        // Allocated in read-only space.
        let mut meta_map = SnapshotByteSink::new();
        let _meta_map = rt::guard(&raw mut meta_map);
        SnapshotByteSink::Put(&raw mut meta_map, SerializerDeserializer::kNewContextlessMetaMap, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut meta_map, MAP_TYPE as u32, rt::EMPTY.as_ptr());
        {
            rt::temp!(t_3, vector_u8);
            CodeCacheUntrustedSectionTest::MakeCodeCache(
                t_3.p(),
                this as *mut CodeCacheUntrustedSectionTest,
                &raw const meta_map,
            );
            vector_vector_u8::push_back(&raw mut caches, t_3.live());
        }
        for cache in
            rt::each(vector_vector_u8::begin(&raw mut caches).__i_, vector_vector_u8::end(&raw mut caches).__i_)
        {
            loop {
                if jump == 0 && AlwaysTrue() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t_4, Matcher_string_ref);
                        !DeathTest::Create(
                            c"Consume(cache)".as_ptr(),
                            {
                                MakeDeathTestMatcher(t_4.p(), c"AllocationType::kOld".as_ptr());
                                t_4.live()
                            },
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            285,
                            &raw mut gtest_dt,
                        )
                    } {
                        jump = 1;
                        continue;
                    }
                    if !gtest_dt.is_null() {
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                        match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                            DeathTest::OVERSEE_TEST => {
                                if !DeathTestImpl::Passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            DeathTest::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                if AlwaysTrue() {
                                    CodeCacheUntrustedSectionTest::Consume(
                                        this as *mut CodeCacheUntrustedSectionTest,
                                        cache,
                                    );
                                }
                                DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                            }
                            _ => {}
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            285,
                            DeathTest::LastMessage(),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_DisallowedSpaces_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7c0);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DisallowedSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_f7c0::release({
                *t_4.p() = __Cr_make_unique_664a_712_7664a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_DisallowedSpaces_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_TrustedBytecodes_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedBytecodes_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedBytecodes_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedBytecodes_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedBytecodes_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedBytecodes_Test),
    pub Setup:
        unsafe fn(*mut CodeCacheUntrustedSectionTest_TrustedBytecodes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_TrustedBytecodes_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_TrustedBytecodes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_TrustedBytecodes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_TrustedBytecodes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut i: i32 = 0;
        while i <= kMaxUInt8 {
            'next: {
                let bytecode = i as SerializerDeserializer_Bytecode;
                if !SerializerDeserializer::IsTrustedBytecode(bytecode) {
                    break 'next;
                }
                let mut untrusted = SnapshotByteSink::new();
                let _untrusted = rt::guard(&raw mut untrusted);
                SnapshotByteSink::Put(&raw mut untrusted, bytecode, rt::EMPTY.as_ptr());
                let mut cache = rt::room!(vector_u8);
                CodeCacheUntrustedSectionTest::MakeCodeCache(
                    &raw mut cache,
                    this as *mut CodeCacheUntrustedSectionTest,
                    &raw const untrusted,
                );
                let _cache = rt::guard(&raw mut cache);
                loop {
                    if jump == 0 && AlwaysTrue() {
                        let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                        if {
                            rt::temp!(t_1, Matcher_string_ref);
                            !DeathTest::Create(
                                c"Consume(cache)".as_ptr(),
                                {
                                    MakeDeathTestMatcher(t_1.p(), c"InTrustedSection".as_ptr());
                                    t_1.live()
                                },
                                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                                297,
                                &raw mut gtest_dt,
                            )
                        } {
                            jump = 1;
                            continue;
                        }
                        if !gtest_dt.is_null() {
                            let _gtest_dt_ptr =
                                rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                            match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                                DeathTest::OVERSEE_TEST => {
                                    if !DeathTestImpl::Passed(
                                        gtest_dt as *mut DeathTestImpl,
                                        ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                                    ) {
                                        jump = 1;
                                        continue;
                                    }
                                }
                                DeathTest::EXECUTE_TEST => {
                                    let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                    if AlwaysTrue() {
                                        CodeCacheUntrustedSectionTest::Consume(
                                            this as *mut CodeCacheUntrustedSectionTest,
                                            &raw const cache,
                                        );
                                    }
                                    DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                                }
                                _ => {}
                            }
                        }
                    } else {
                        jump = 0;
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::ctor(t_2.p());
                            let a_3 = t_2.live() as *const Message;
                            AssertHelper::ctor(
                                t_4.p(),
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                                297,
                                DeathTest::LastMessage(),
                            );
                            AssertHelper::op_assign(t_4.live(), a_3);
                        }
                        return;
                    }
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_TrustedBytecodes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b98);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TrustedBytecodes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                289,
            ),
            unique_ptr_1b98::release({
                *t_4.p() = make_unique_9661();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_TrustedBytecodes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadExternalString_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalString_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalString_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalString_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalString_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalString_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_OffThreadExternalString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_OffThreadExternalString_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_OffThreadExternalString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_OffThreadExternalString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_OffThreadExternalString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut stress_background_compile = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut stress_background_compile,
            &raw mut (*v8_flags.p()).stress_background_compile,
            true,
        );
        let _stress_background_compile = rt::guard(&raw mut stress_background_compile);
        let live_external = MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                StaticOneByteResource::new(
                    CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_TestBody_kExternalData.p() as *const i8,
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ));
        let resource_handle = HeapObject::ReadField_u32(
            &raw const (*Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const live_external), false)
                .op_arrow()
                .op_arrow()
                .op_arrow())
            .base
            .base
            .base,
            Internals::kStringResourceOffset as usize,
        );
        let kPayloadSlots = (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32;
        let mut payload: [u32; 4] = [0; 4];
        payload[1] = (size_of::<[i8; 6]>() - 1) as u32;
        payload[2] = resource_handle;
        let mut extra_object = SnapshotByteSink::new();
        let _extra_object = rt::guard(&raw mut extra_object);
        SnapshotByteSink::Put(
            &raw mut extra_object,
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode(snapshot_space::kOld),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut extra_object, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(
            &raw mut extra_object,
            root_index::kExternalOneByteStringMap as u32,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut extra_object, SerializerDeserializer::kVariableRawData, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut extra_object, kPayloadSlots, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutRaw(
            &raw mut extra_object,
            &raw mut payload as *const u8,
            size_of::<[u32; 4]>(),
            rt::EMPTY.as_ptr(),
        );
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::MakeCodeCache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const extra_object,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"is_main_thread()".as_ptr());
                            t_2.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        340,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        340,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0b13);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OffThreadExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                301,
            ),
            unique_ptr_0b13::release({
                *t_4.p() = make_unique_0a0f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_OffThreadExternalString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_TestBody_kExternalData: rt::Const<[i8; 6]> =
    rt::Const::new(rt::chars(b"hello"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut stress_background_compile = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut stress_background_compile,
            &raw mut (*v8_flags.p()).stress_background_compile,
            true,
        );
        let _stress_background_compile = rt::guard(&raw mut stress_background_compile);
        Factory::InternalizeUtf8String(
            Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            string_view::__Cr_new_i8_ptr_1bb49(
                CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_TestBody_kExternalData.p()
                    as *const i8,
            ),
        );
        let live_external = MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                StaticOneByteResource::new(
                    CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_TestBody_kExternalData.p()
                        as *const i8,
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ));
        let raw_live = Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const live_external), false);
        let kPayloadSlots = (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32;
        let mut payload: [u32; 4] = [0; 4];
        rt::memcpy_inline(
            &raw mut payload as *mut rt::c_void,
            HeapObject::address(&raw const (*raw_live.op_arrow().op_arrow().op_arrow()).base.base.base)
                .wrapping_add(kTaggedSize as usize) as *const rt::c_void,
            size_of::<[u32; 4]>(),
        );
        let mut extra_object = SnapshotByteSink::new();
        let _extra_object = rt::guard(&raw mut extra_object);
        SnapshotByteSink::Put(
            &raw mut extra_object,
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode(snapshot_space::kOld),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut extra_object, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(
            &raw mut extra_object,
            root_index::kExternalInternalizedOneByteStringMap as u32,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut extra_object, SerializerDeserializer::kVariableRawData, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut extra_object, kPayloadSlots, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutRaw(
            &raw mut extra_object,
            &raw mut payload as *const u8,
            size_of::<[u32; 4]>(),
            rt::EMPTY.as_ptr(),
        );
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::MakeCodeCache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const extra_object,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"Consume(cache)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_2.p(), c"is_main_thread()".as_ptr());
                            t_2.live()
                        },
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        376,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                CodeCacheUntrustedSectionTest::Consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        376,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6af0);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OffThreadExternalStringMakeThin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_6af0::release({
                *t_4.p() = make_unique_877b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_TestBody_kExternalData: rt::Const<
    [i8; 6],
> = rt::Const::new(rt::chars(b"hello"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test {
    pub base: CodeCacheUntrustedSectionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test),
    pub SetUp: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test),
    pub TearDown: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test),
    pub TestBody: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test),
    pub Setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_vtable {
        destroy: CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::ctor(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut concurrent_cache_deserialization = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(
            &raw mut concurrent_cache_deserialization,
            &raw mut (*v8_flags.p()).concurrent_cache_deserialization,
            true,
        );
        let _concurrent_cache_deserialization = rt::guard(&raw mut concurrent_cache_deserialization);
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let donor = Map::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        rt::check!(Maybe_bool::FromJust(&mut Object::CreateDataProperty_Local_Name(Local_Object::op_arrow(&donor.As_Object()), TestWithContext::context(this as *const TestWithContext), Local_Name::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"rehash_test_prop".as_ptr())), Local_Value::new_Integer(Integer::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), 1)))), V8_Fatal, c"donor.As<v8::Object>() ->CreateDataProperty(context(), NewString(\"rehash_test_prop\"), v8::Integer::New(isolate(), 1)) .FromJust()");
        let custom_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(
                Cast_HeapObject_JSMap_Tagged(
                    Utils::OpenDirectHandle(Local_Map::op_deref(&raw const donor), false).op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
        );
        let _cmp = CmpEQImpl_InstanceType_InstanceType(
            crate::src::objects::map::Map::instance_type(custom_map.op_arrow().op_arrow().op_arrow()),
            JS_MAP_TYPE,
        );
        rt::check!(_cmp, V8_Fatal, c"custom_map->instance_type() == JS_MAP_TYPE");
        let size_in_tagged =
            crate::src::objects::map::Map::instance_size_in_words(custom_map.op_arrow().op_arrow().op_arrow());
        let _cmp = CmpGEImpl_i32_i32(size_in_tagged, 4);
        rt::check!(_cmp, V8_Fatal, c"size_in_tagged >= 4");
        let sync_string = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)),
            string_view::__Cr_new_i8_ptr_1bb49(
                CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_kSyncString.p() as *const i8,
            ),
        ));
        rt::check!(
            IsSeqOneByteString_Tagged_HeapObject(sync_string.op_deref().base),
            V8_Fatal,
            c"IsSeqOneByteString(*sync_string)"
        );
        let kStringSizeInTagged: u32 = 6;
        let kStringPayloadSlots: u32 = 5;
        let mut untrusted = SnapshotByteSink::new();
        let _untrusted = rt::guard(&raw mut untrusted);
        // Deserialized while custom_map has NAME_DICTIONARY_TYPE so it is queued for
        // rehashing, then custom_map is flipped back to JS_MAP_TYPE at the sync
        // point before OffThreadObjectDeserializer::Deserialize calls Rehash().
        SnapshotByteSink::Put(
            &raw mut untrusted,
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode(snapshot_space::kOld),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, root_index::kRegExpMultipleCache as u32, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, root_index::kEmptyFixedArray as u32, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, root_index::kEmptyFixedArray as u32, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, root_index::kEmptyOrderedHashMap as u32, rt::EMPTY.as_ptr());
        for _ in 4..size_in_tagged {
            SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
            SnapshotByteSink::PutUint30(&raw mut untrusted, root_index::kUndefinedValue as u32, rt::EMPTY.as_ptr());
        }
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(
            &raw mut untrusted,
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode(snapshot_space::kOld),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(
            &raw mut untrusted,
            root_index::kInternalizedOneByteStringMap as u32,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::PutUint30(&raw mut untrusted, kStringSizeInTagged, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kVariableRawData, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, kStringPayloadSlots, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutRaw(
            &raw mut untrusted,
            HeapObject::address(&raw const (*sync_string.op_arrow().op_arrow().op_arrow()).base.base.base)
                .wrapping_add(kTaggedSize as usize) as *const u8,
            kStringPayloadSlots.wrapping_mul(kTaggedSize as u32) as usize,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_u8);
        CodeCacheUntrustedSectionTest::ProduceCodeCache(&raw mut cache, this as *mut CodeCacheUntrustedSectionTest);
        let _cache = rt::guard(&raw mut cache);
        vector_u8::resize(&raw mut cache, SerializedCodeData::kHeaderSize as usize);
        let mut trusted = SnapshotByteSink::new();
        let _trusted = rt::guard(&raw mut trusted);
        SnapshotByteSink::PutUint30(&raw mut trusted, 0, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut trusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        while !IsAligned_usize_isize(vector_u8::size(SnapshotByteSink::data(&raw const trusted)), kPointerAlignment) {
            SnapshotByteSink::Put(&raw mut trusted, SerializerDeserializer::kNop, rt::EMPTY.as_ptr());
        }
        vector_u8::insert___wrap_iter_const_u8_ptr_0(
            &raw mut cache,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut cache)),
            vector_u8::begin_const(SnapshotByteSink::data(&raw const trusted)),
            vector_u8::end_const(SnapshotByteSink::data(&raw const trusted)),
        );
        SetHeaderValue(
            &raw mut cache,
            SerializedData::kTrustedPayloadLengthOffset,
            vector_u8::size(SnapshotByteSink::data(&raw const trusted)) as u32,
        );
        vector_u8::insert___wrap_iter_const_u8_ptr_0(
            &raw mut cache,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut cache)),
            vector_u8::begin_const(SnapshotByteSink::data(&raw const untrusted)),
            vector_u8::end_const(SnapshotByteSink::data(&raw const untrusted)),
        );
        vector_u8::insert_usize(
            &raw mut cache,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(&raw mut cache)),
            3,
            &SerializerDeserializer::kNop,
        );
        while !IsAligned_usize_isize(vector_u8::size(&raw const cache), kPointerAlignment) {
            vector_u8::__Cr_push_back_u8_ref_069f1(&raw mut cache, &mut SerializerDeserializer::kNop);
        }
        UpdateHeader(&raw mut cache);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ custom_map->set_instance_type(NAME_DICTIONARY_TYPE); i_isolate() ->roots_table() .slot(RootIndex::kRegExpMultipleCache) .store(*custom_map); auto* sync = base::SynchronizationPointSupport::Get(); constexpr auto kTimeout = base::TimeDelta::FromSeconds(10); sync->RequestBlockAt(\"MakeThinString\", kTimeout); std::unique_ptr<v8::ScriptCompiler::ConsumeCodeCacheTask> task( v8::ScriptCompiler::StartConsumingCodeCache( isolate(), std::make_unique<v8::ScriptCompiler::CachedData>( cache.data(), static_cast<int>(cache.size()), v8::ScriptCompiler::CachedData::BufferNotOwned))); do { if ((__builtin_expect(!!(!((task) != nullptr)), 0))) { V8_Fatal(\"Check failed: %s.\", \"(task) != nullptr\"); } } while (false); DeserializeThread thread(std::move(task)); do { if ((__builtin_expect(!!(!(thread.Start())), 0))) { V8_Fatal(\"Check failed: %s.\", \"thread.Start()\"); } } while (false); do { if ((__builtin_expect(!!(!(sync->WaitUntilBlocked(\"MakeThinString\", kTimeout))), 0))) { V8_Fatal(\"Check failed: %s.\", \"sync->WaitUntilBlocked(\\\"MakeThinString\\\", kTimeout)\"); } } while (false); custom_map->set_instance_type(JS_MAP_TYPE); do { if ((__builtin_expect(!!(!(sync->Resume(\"MakeThinString\"))), 0))) { V8_Fatal(\"Check failed: %s.\", \"sync->Resume(\\\"MakeThinString\\\")\"); } } while (false); thread.ParkedJoin(i_isolate()->main_thread_local_isolate()); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), c"is_main_thread()".as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 500, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_default_delete_DeathTest_0(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                {
                                    crate::src::objects::map::Map::set_instance_type(
                                        custom_map.op_arrow().op_arrow().op_arrow(),
                                        NAME_DICTIONARY_TYPE,
                                    );
                                    RootsTable::slot(
                                        Isolate::roots_table(v8_TestWithIsolate::i_isolate(
                                            this as *const v8_TestWithIsolate,
                                        )),
                                        root_index::kRegExpMultipleCache,
                                    )
                                    .store(Tagged_Object::new_TaggedImpl_1_usize(custom_map.op_deref().base.base));
                                    let sync = SynchronizationPointSupport::Get();
                                    let kTimeout = TimeDelta { delta_: 10000000 };
                                    {
                                        rt::temp!(t_2, string);
                                        string::ctor_0(t_2.p(), c"MakeThinString".as_ptr(), rt::zeroed!(allocator_i8));
                                        SynchronizationPointSupport::RequestBlockAt(sync, t_2.live(), kTimeout);
                                    }
                                    let mut task = unique_ptr_ConsumeCodeCacheTask::new_bd7c(
                                        ScriptCompiler::StartConsumingCodeCache(
                                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                                            make_unique_CachedData_8da1(
                                                vector_u8::data(&raw mut cache),
                                                vector_u8::size(&raw const cache) as i32,
                                                ScriptCompiler_CachedData::BufferNotOwned,
                                            ),
                                        ),
                                    );
                                    let _task = rt::guard(&raw mut task);
                                    rt::check!(
                                        !op_eq_3f0d(task, std::ptr::null_mut::<rt::c_void>()),
                                        V8_Fatal,
                                        c"(task) != nullptr"
                                    );
                                    rt::large!(thread, CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread);
                                    CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread::ctor(thread, unique_ptr_ConsumeCodeCacheTask::new(&raw mut task));
                                    let _thread = rt::guard(thread);
                                    rt::check!(
                                        Thread::Start(&raw mut (*thread).base.base.base),
                                        V8_Fatal,
                                        c"thread.Start()"
                                    );
                                    rt::check!(
                                        SynchronizationPointSupport::WaitUntilBlocked(
                                            sync,
                                            string_view { __data_: c"MakeThinString".as_ptr(), __size_: 14 },
                                            kTimeout
                                        ),
                                        V8_Fatal,
                                        c"sync->WaitUntilBlocked(\"MakeThinString\", kTimeout)"
                                    );
                                    crate::src::objects::map::Map::set_instance_type(
                                        custom_map.op_arrow().op_arrow().op_arrow(),
                                        JS_MAP_TYPE,
                                    );
                                    rt::check!(
                                        SynchronizationPointSupport::Resume(
                                            sync,
                                            string_view { __data_: c"MakeThinString".as_ptr(), __size_: 14 }
                                        ),
                                        V8_Fatal,
                                        c"sync->Resume(\"MakeThinString\")"
                                    );
                                    ParkingThread::ParkedJoin_LocalIsolate_ptr(
                                        thread as *mut ParkingThread,
                                        Isolate::main_thread_local_isolate(v8_TestWithIsolate::i_isolate(
                                            this as *const v8_TestWithIsolate,
                                        )),
                                    );
                                }
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        500,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ba9f_7ba9f);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OffThreadRehashJSMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver_CodeCacheUntrustedSectionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                379,
            ),
            __Cr_unique_ptr_ba9f_7ba9f::release({
                *t_4.p() = make_unique_7462();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CodeCacheUntrustedSectionTest::dtor(this as *mut CodeCacheUntrustedSectionTest);
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_kSyncString: rt::Const<[i8; 12]> =
    rt::Const::new(rt::chars(b"rehash_sync"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread {
    pub base: ParkingThread,
    pub task_: unique_ptr_ConsumeCodeCacheTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread_vtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread),
    pub Run: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread),
    pub NotifyStartedAndDispatch:
        unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread),
    pub Dispatch: unsafe fn(*mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread),
}

impl rt::Destroy for CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread) {
        CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread::dtor(this)
    }
}

pub static CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread_vtable {
        destroy: CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread::dtor,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ConsumeCodeCacheTask::dtor(&raw mut (*this).task_);
        ParkingThread::dtor(this as *mut ParkingThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut task: unique_ptr_ConsumeCodeCacheTask) {
        let _task = rt::guard(&raw mut task);
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"DeserializeThread".as_ptr(), 2 * MB),
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        (*this).task_ = unique_ptr_ConsumeCodeCacheTask::new(&raw mut task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ConsumeCodeCacheTask::Run((*this).task_.op_arrow()); }
}
