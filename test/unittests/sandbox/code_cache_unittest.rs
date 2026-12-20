// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/code-cache-unittest.cc

use crate::instance_types;
use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, MB};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Integer, Name, String_, String__ExternalOneByteStringResource};
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
    UnboundScript,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_53fd_e52a46f4ba2253fd, __Cr_unique_ptr_ba9f_7ba9f,
    __Cr_unique_ptr_e90c_0e90c, make_unique_T_712, op_eq, unique_ptr_0b13, unique_ptr_1349, unique_ptr_1b98,
    unique_ptr_3760, unique_ptr_3a65, unique_ptr_68a9, unique_ptr_6af0, unique_ptr_7991, unique_ptr_CachedData,
    unique_ptr_ConsumeCodeCacheTask, unique_ptr_DeathTest, unique_ptr_bd14, unique_ptr_ef40, unique_ptr_f481,
    unique_ptr_f7c0,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_vector_u8};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BitField_CodeKind_0_4, base_kShift_185f4};
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_eb435};
use crate::src::base::macros::Use;
use crate::src::base::memory::{ReadLittleEndianValue_usize, WriteLittleEndianValue_usize};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::base_VectorOf_T_256_c0fd9;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{allocation_type, kMaxUInt8, kPointerAlignment, kRelaxedStore, kTaggedSize};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::copies::base::macros::IsAligned_usize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, handle_HeapObject, indirect_handle_Isolate_ptr};
use crate::src::heap::factory::Factory;
use crate::src::heap::parked_scope::ParkingThread;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_00f89,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::heap_object::{HeapObject, IsSeqOneByteString_Tagged_HeapObject};
use crate::src::objects::js_collection::JSMap;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::ExternalOneByteString;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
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
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::__algorithm::copy::copy_50be;
use crate::test_::unittests::copies::lib::__algorithm::search::search_b35c;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_CachedData_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CodeCacheTrustedSectionTest, GetTypeId_CodeCacheUntrustedSectionTest,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    StaticOneByteResource, WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

// In official builds we drop the message in CHECK so we cannot check for it in
// these tests.

pub static kSource: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"function f() { return 42; }; f();"));

pub unsafe fn SetHeaderValue(data: *mut vector_JsType, offset: u32, value: u32) {
    WriteLittleEndianValue_usize::<u32>(vector_JsType::data(data).offset(offset as isize) as usize, value);
}

pub unsafe fn UntrustedSectionOffset(data: *const vector_JsType) -> u32 {
    SerializedCodeData::kHeaderSize.wrapping_add(ReadLittleEndianValue_usize::<u32>(
        vector_JsType::data_const(data).offset(SerializedData::kTrustedPayloadLengthOffset as isize) as usize,
    ))
}

/// Updates the payload length and the checksum after changing the payload.
pub unsafe fn UpdateHeader(data: *mut vector_JsType) {
    let payload = base_VectorOf_T_256_c0fd9::<u8>(data)
        .SubVectorFrom(SerializedCodeData::kHeaderSize as usize)
        .to_Vector_const_u8_u8();
    SetHeaderValue(data, SerializedData::kPayloadLengthOffset, payload.size() as u32);
    SetHeaderValue(data, SerializedCodeData::kChecksumOffset, Checksum(payload));
}

/// Returns a BytecodeWrapper that refers to the trusted export at |index|, as
/// the serializer encodes it.
pub unsafe fn BytecodeWrapperWithExport(ret: *mut vector_JsType, index: u32) {
    let mut object = SnapshotByteSink::new();
    let _object = rt::guard(&raw mut object);
    SnapshotByteSink::Put(
        &raw mut object,
        SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(snapshot_space::kOld),
        rt::EMPTY.as_ptr(),
    );
    SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
    SnapshotByteSink::PutUint30(&raw mut object, root_index::kBytecodeWrapperMap as u32, rt::EMPTY.as_ptr());
    SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kTrustedPointerPrefix, rt::EMPTY.as_ptr());
    SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kTrustedExportRef, rt::EMPTY.as_ptr());
    SnapshotByteSink::PutUint30(&raw mut object, index, rt::EMPTY.as_ptr());
    vector_JsType::__Cr_ctor_T_b7b0f(ret, SnapshotByteSink::data(&raw const object));
}

/// Corrupted in-sandbox objects must not make the code serializer put arbitrary
/// trusted objects or external pointers into the trusted section.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
    pub sfi_: Handle<SharedFunctionInfo>,
    pub name_: Handle<HeapObject>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const CodeCacheTrustedSectionTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).sfi_ = Handle::<SharedFunctionInfo>::new();
        (*this).name_ = Handle::<HeapObject>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    /// Compiles kSource. The script name is an in-sandbox object that the code
    /// serializer visits.
    #[inline]
    pub unsafe fn Compile(this: *mut Self) {
        rt::local!(origin, ScriptOrigin);
        {
            rt::temp!(t_1, string);
            string::ctor_0_usize_i8_allocator_i8_ref_1051(t_1.p(), 256, b'n' as i8, rt::zeroed!(allocator<i8>));
            ScriptOrigin::ctor(
                origin,
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        string::__Cr_c_str_const_e0295(t_1.live()),
                    ),
                ),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new(),
            );
        }
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                kSource.p() as *const i8,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        (*this).sfi_ = indirect_handle_Isolate_ptr::<SharedFunctionInfo>(
            Utils::OpenDirectHandle_UnboundScript_ptr(
                Local::<UnboundScript>::op_deref(&MaybeLocal::<UnboundScript>::ToLocalChecked(
                    &mut ScriptCompiler::CompileUnboundScript(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        &raw mut source,
                        ScriptCompiler::kNoCompileOptions,
                        ScriptCompiler::kNoCacheNoReason,
                    ),
                )),
                false,
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        (*this).name_ = handle_HeapObject(
            Cast_HeapObject_Object_Tagged(
                Script::name(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                        SharedFunctionInfo::script((*this).sfi_.internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
    }

    #[inline]
    pub unsafe fn Serialize(this: *mut Self) -> *mut ScriptCompiler_CachedData {
        CodeSerializer::Serialize(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            (*this).sfi_,
        )
    }

    /// Serializes with the script name disguised as an object with |map|.
    #[inline]
    pub unsafe fn SerializeWithNameMap(
        this: *mut Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> *mut ScriptCompiler_CachedData {
        HeapObject::set_map_word((*this).name_.internal_op_arrow_const_3ce6b().op_arrow(), map, kRelaxedStore);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                HeapObject::WriteField::<u32>(
                                    (*this).base.name_.internal_op_arrow_const_3ce6b().op_arrow(),
                                    Code::kFlagsOffset as usize,
                                    BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(
                                        code_kind::BASELINE,
                                    ),
                                );
                                CodeCacheTrustedSectionTest::SerializeWithNameMap(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                                        ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<
                                            WithIsolateMixin_TestWithPlatform,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                125,
            ),
            unique_ptr_bd14::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test>>(
                    TestFactoryImpl::<CodeCacheTrustedSectionTest_InSandboxBaselineCode_Test>::internal_new_e6b8c(),
                );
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                HeapObject::WriteField::<u32>(
                                    (*this).base.name_.internal_op_arrow_const_3ce6b().op_arrow(),
                                    Code::kFlagsOffset as usize,
                                    BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(
                                        code_kind::BUILTIN,
                                    ),
                                );
                                CodeCacheTrustedSectionTest::SerializeWithNameMap(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                                        ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<
                                            WithIsolateMixin_TestWithPlatform,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_3760::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test>>(
                    TestFactoryImpl::<CodeCacheTrustedSectionTest_InSandboxBuiltinCode_Test>::internal_new_978f7(),
                );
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
        rt::local!(flag_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            flag_scope,
            &raw mut (*v8_flags.p()).interpreted_frames_native_stack,
            true,
        );
        let _flag_scope = rt::guard(flag_scope);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                                        ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<
                                            WithIsolateMixin_TestWithPlatform,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                147,
            ),
            __Cr_unique_ptr_53fd_e52a46f4ba2253fd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test>,
                >(TestFactoryImpl::<
                    CodeCacheTrustedSectionTest_InSandboxInterpreterData_Test,
                >::internal_new_82fbf());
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                    internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                                        ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<
                                            WithIsolateMixin_TestWithPlatform,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_ef40::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test>,
                >(TestFactoryImpl::<
                    CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test,
                >::internal_new_1265d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_InSandboxExposedTrustedObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

/// The address of the Foreign is a known external reference, but its tag must
/// not be in a code cache.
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
        // The address of the Foreign is a known external reference, but its tag must
        // not be in a code cache.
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                Script::set_name(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(SharedFunctionInfo::script((*this).base.sfi_.internal_op_arrow_const_e867b().op_arrow()), SourceLocation::CurrentIfDebug()).op_arrow(), Tagged_Object::new_TaggedImpl_1_usize(Factory::NewForeign::<77>(Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>)), ExternalReference::address(&ExternalReference::isolate_address_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>))), allocation_type::kYoung).internal_op_deref_const_a21ff().base.base), UPDATE_WRITE_BARRIER);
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
        string::ctor_0(t_1.p(), c"CodeCacheTrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheTrustedSectionTest(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_1349::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test>,
                >(TestFactoryImpl::<
                    CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test,
                >::internal_new_bf701());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTest_NonSerializableExternalPointerTag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeCacheTrustedSectionTest::dtor(this as *mut CodeCacheTrustedSectionTest); }
}

/// Out-of-bounds indices into the deserializer's vectors are caught by the
/// libc++ hardening, which crashes without a message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeCacheUntrustedSectionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn ProduceCodeCache(ret: *mut vector_JsType, this: *mut Self) {
        CompilationCache::DisableScriptAndEval(Isolate::compilation_cache(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let mut source = ScriptCompiler_Source::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                kSource.p() as *const i8,
            ),
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let mut cache = unique_ptr_CachedData::new_165(ScriptCompiler::CreateCodeCache(
            MaybeLocal::<UnboundScript>::ToLocalChecked(&mut ScriptCompiler::CompileUnboundScript(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            )),
        ));
        let _cache = rt::guard(&raw mut cache);
        vector_JsType::__Cr_ctor_T_T_211_ffbdf(
            ret,
            (*cache.op_arrow()).data,
            (*cache.op_arrow()).data.offset((*cache.op_arrow()).length as isize),
        );
    }

    /// Returns a code cache for kSource whose untrusted section is replaced by
    /// |root|.
    #[inline]
    pub unsafe fn MakeCodeCache(ret: *mut vector_JsType, this: *mut Self, root: *const SnapshotByteSink) {
        Self::ProduceCodeCache(ret, this);
        let _data = rt::guard(ret);
        vector_JsType::__Cr_resize_usize_cfbe3(ret, UntrustedSectionOffset(ret) as usize);
        vector_JsType::__Cr_insert_T_T_T_542_3e311(
            ret,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
            vector_JsType::begin_const(SnapshotByteSink::data(root)),
            vector_JsType::end_const(SnapshotByteSink::data(root)),
        );
        // End of the root's deferred objects and of the untrusted section.
        vector_JsType::insert___wrap_iter_const_u8_ptr_usize_u8_ref(
            ret,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
            2,
            &SerializerDeserializer::kSynchronize,
        );
        // Padding as added by Serializer::Pad.
        vector_JsType::insert___wrap_iter_const_u8_ptr_usize_u8_ref(
            ret,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
            3,
            &SerializerDeserializer::kNop,
        );
        while !IsAligned_usize_isize(vector_JsType::size(ret), kPointerAlignment) {
            vector_JsType::__Cr_push_back_T_780bf(ret, SerializerDeserializer::kNop);
        }
        UpdateHeader(ret);
        core::mem::forget(_data);
    }

    #[inline]
    pub unsafe fn Consume(this: *mut Self, data: *const vector_JsType) {
        let mut source = ScriptCompiler_Source::new(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                kSource.p() as *const i8,
            ),
            {
                let p_1 = rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
                ScriptCompiler_CachedData::ctor(
                    p_1,
                    vector_JsType::data_const(data),
                    vector_JsType::size(data) as i32,
                    ScriptCompiler_CachedData::BufferNotOwned,
                );
                p_1
            },
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<MaybeLocal<UnboundScript>>(&mut ScriptCompiler::CompileUnboundScript(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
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
        let mut cache = rt::room!(vector_JsType);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                216,
            ),
            unique_ptr_3a65::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test>>(
                    TestFactoryImpl::<CodeCacheUntrustedSectionTest_RootIndexOutOfBounds_Test>::internal_new_647d2(),
                );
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
        let mut cache = rt::room!(vector_JsType);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_f481::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    CodeCacheUntrustedSectionTest_ExternalReferenceIndexOutOfBounds_Test,
                >::internal_new_23fc0());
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
        let mut cache = rt::room!(vector_JsType);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_e90c_0e90c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test>,
                >(TestFactoryImpl::<
                    CodeCacheUntrustedSectionTest_BackingStoreLongerThanSection_Test,
                >::internal_new_bb30d());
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
        let mut cache = rt::room!(vector_JsType);
        CodeCacheUntrustedSectionTest::ProduceCodeCache(&raw mut cache, this as *mut CodeCacheUntrustedSectionTest);
        let _cache = rt::guard(&raw mut cache);
        // The wrapper of the top-level bytecode, which is export 0.
        rt::local!(wrapper, vector_JsType);
        BytecodeWrapperWithExport(wrapper, 0);
        let _wrapper = rt::guard(wrapper);
        let it = search_b35c(
            vector_JsType::begin(&raw mut cache)
                .__Cr_op_add_isize_const_972f5(UntrustedSectionOffset(&raw const cache) as isize),
            vector_JsType::end(&raw mut cache),
            vector_JsType::begin(wrapper),
            vector_JsType::end(wrapper),
        );
        rt::check!(!__Cr_op_eq_T_T_bc68b::<u8>(it, vector_JsType::end(&raw mut cache)), V8_Fatal, c"it != cache.end()");
        // Out of bounds, and encoded in one byte like 0.
        rt::local!(out_of_bounds, vector_JsType);
        BytecodeWrapperWithExport(out_of_bounds, 63);
        let _out_of_bounds = rt::guard(out_of_bounds);
        let _cmp = CmpEQImpl_usize_usize(vector_JsType::size(out_of_bounds), vector_JsType::size(wrapper));
        rt::check!(_cmp, V8_Fatal, c"out_of_bounds.size() == wrapper.size()");
        copy_50be(vector_JsType::begin(out_of_bounds), vector_JsType::end(out_of_bounds), it);
        UpdateHeader(&raw mut cache);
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
                        255,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                        255,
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

pub static CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_test_info_() {
    *CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7991);
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_7991::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    CodeCacheUntrustedSectionTest_TrustedExportIndexOutOfBounds_Test,
                >::internal_new_5cd43());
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

/// Untrusted references are only valid in the trusted section, so there are no
/// objects to refer to yet.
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
        // Untrusted references are only valid in the trusted section, so there are no
        // objects to refer to yet.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut untrusted = SnapshotByteSink::new();
        let _untrusted = rt::guard(&raw mut untrusted);
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kUntrustedRef, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut untrusted, 0, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_JsType);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                260,
            ),
            unique_ptr_68a9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test>,
                >(TestFactoryImpl::<
                    CodeCacheUntrustedSectionTest_UntrustedRefInUntrustedSection_Test,
                >::internal_new_24a68());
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
            let range_1 = initializer_list::<u8> { __begin_: &raw mut t_1 as *const SnapshotSpace, __size_: 2 };
            for space in rt::values(range_1.begin(), range_1.end()) {
                let mut object = SnapshotByteSink::new();
                let _object = rt::guard(&raw mut object);
                SnapshotByteSink::Put(
                    &raw mut object,
                    SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(space),
                    rt::EMPTY.as_ptr(),
                );
                SnapshotByteSink::Put(&raw mut object, SerializerDeserializer::kRootArray, rt::EMPTY.as_ptr());
                SnapshotByteSink::PutUint30(&raw mut object, root_index::kFixedArrayMap as u32, rt::EMPTY.as_ptr());
                SnapshotByteSink::PutUint30(&raw mut object, 2, rt::EMPTY.as_ptr());
                {
                    rt::temp!(t_2, vector_JsType);
                    CodeCacheUntrustedSectionTest::MakeCodeCache(
                        t_2.p(),
                        this as *mut CodeCacheUntrustedSectionTest,
                        &raw const object,
                    );
                    vector_vector_u8::__Cr_push_back_T_5c91b(&raw mut caches, t_2.live());
                }
            }
        }
        // Allocated in read-only space.
        let mut meta_map = SnapshotByteSink::new();
        let _meta_map = rt::guard(&raw mut meta_map);
        SnapshotByteSink::Put(&raw mut meta_map, SerializerDeserializer::kNewContextlessMetaMap, rt::EMPTY.as_ptr());
        SnapshotByteSink::PutUint30(&raw mut meta_map, instance_types::MAP_TYPE as u32, rt::EMPTY.as_ptr());
        {
            rt::temp!(t_3, vector_JsType);
            CodeCacheUntrustedSectionTest::MakeCodeCache(
                t_3.p(),
                this as *mut CodeCacheUntrustedSectionTest,
                &raw const meta_map,
            );
            vector_vector_u8::__Cr_push_back_T_5c91b(&raw mut caches, t_3.live());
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
                        let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_f7c0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeCacheUntrustedSectionTest_DisallowedSpaces_Test>>(
                    TestFactoryImpl::<CodeCacheUntrustedSectionTest_DisallowedSpaces_Test>::internal_new_adf63(),
                );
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
                let mut cache = rt::room!(vector_JsType);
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
                            let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                289,
            ),
            unique_ptr_1b98::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeCacheUntrustedSectionTest_TrustedBytecodes_Test>>(
                    TestFactoryImpl::<CodeCacheUntrustedSectionTest_TrustedBytecodes_Test>::internal_new_9c408(),
                );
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
        rt::local!(stress_background_compile, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            stress_background_compile,
            &raw mut (*v8_flags.p()).stress_background_compile,
            true,
        );
        let _stress_background_compile = rt::guard(stress_background_compile);
        let live_external = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                StaticOneByteResource::new(
                    CodeCacheUntrustedSectionTest_OffThreadExternalString_Test_TestBody_kExternalData.p() as *const i8,
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ));
        let resource_handle = HeapObject::ReadField::<u32>(
            Utils::OpenDirectHandle_String__ptr(Local::<String_>::op_deref(&raw const live_external), false)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const HeapObject,
            Internals::kStringResourceOffset as usize,
        );
        let kPayloadSlots = (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32;
        let mut payload: [u32; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize] =
            [0; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize];
        payload[1] = (size_of::<[i8; 6]>() - 1) as u32;
        payload[2] = resource_handle;
        let mut extra_object = SnapshotByteSink::new();
        let _extra_object = rt::guard(&raw mut extra_object);
        SnapshotByteSink::Put(
            &raw mut extra_object,
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(snapshot_space::kOld),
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
            size_of::<[u32; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize]>(),
            rt::EMPTY.as_ptr(),
        );
        let mut cache = rt::room!(vector_JsType);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    301,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                301,
            ),
            unique_ptr_0b13::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheUntrustedSectionTest_OffThreadExternalString_Test>,
                >(TestFactoryImpl::<
                    CodeCacheUntrustedSectionTest_OffThreadExternalString_Test,
                >::internal_new_cb7f6());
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
        rt::local!(stress_background_compile, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            stress_background_compile,
            &raw mut (*v8_flags.p()).stress_background_compile,
            true,
        );
        let _stress_background_compile = rt::guard(stress_background_compile);
        Factory::InternalizeUtf8String(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_TestBody_kExternalData.p()
                    as *const i8,
            ),
        );
        let live_external = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalOneByte(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                StaticOneByteResource::new(
                    CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test_TestBody_kExternalData.p()
                        as *const i8,
                ),
            ) as *mut String__ExternalOneByteStringResource,
        ));
        let raw_live = Utils::OpenDirectHandle_String__ptr(Local::<String_>::op_deref(&raw const live_external), false);
        let kPayloadSlots = (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32;
        let mut payload: [u32; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize] =
            [0; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize];
        rt::memcpy_inline(
            &raw mut payload as *mut rt::c_void,
            HeapObject::address(raw_live.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .wrapping_add(kTaggedSize as usize) as *const rt::c_void,
            size_of::<[u32; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize]>(),
        );
        let mut extra_object = SnapshotByteSink::new();
        let _extra_object = rt::guard(&raw mut extra_object);
        SnapshotByteSink::Put(
            &raw mut extra_object,
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(snapshot_space::kOld),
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
            size_of::<[u32; (size_of::<ExternalOneByteString>() / kTaggedSize as usize - 1) as u32 as usize]>(),
            rt::EMPTY.as_ptr(),
        );
        let mut cache = rt::room!(vector_JsType);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_6af0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test>,
                >(TestFactoryImpl::<
                    CodeCacheUntrustedSectionTest_OffThreadExternalStringMakeThin_Test,
                >::internal_new_fd050());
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
        rt::local!(concurrent_cache_deserialization, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            concurrent_cache_deserialization,
            &raw mut (*v8_flags.p()).concurrent_cache_deserialization,
            true,
        );
        let _concurrent_cache_deserialization = rt::guard(concurrent_cache_deserialization);
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let donor = crate::include::v8_container::Map::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut Object::CreateDataProperty_Local_Name(Local::<Object>::op_arrow(&donor.v8_As_const_432_fa655::<Object>()), WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<WithDefaultPlatformMixin<Test>>(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>), Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"rehash_test_prop".as_ptr())), Local::<Value>::new_T_373::<Integer>(Integer::New(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>), 1)))), V8_Fatal, c"donor.As<v8::Object>() ->CreateDataProperty(context(), NewString(\"rehash_test_prop\"), v8::Integer::New(isolate(), 1)) .FromJust()");
        let custom_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(
                internal_Cast_T_SourceLocation_520_00f89::<JSMap>(
                    Utils::OpenDirectHandle(
                        Local::<crate::include::v8_container::Map>::op_deref(&raw const donor),
                        false,
                    )
                    .internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            Map::instance_type(custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            instance_types::JS_MAP_TYPE,
        );
        rt::check!(_cmp, V8_Fatal, c"custom_map->instance_type() == JS_MAP_TYPE");
        let size_in_tagged =
            Map::instance_size_in_words(custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let _cmp = CmpGEImpl_i32_i32(size_in_tagged, 4);
        rt::check!(_cmp, V8_Fatal, c"size_in_tagged >= 4");
        let sync_string = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
            Factory::InternalizeUtf8String(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                    CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_kSyncString.p() as *const i8,
                ),
            ),
        );
        rt::check!(
            IsSeqOneByteString_Tagged_HeapObject(sync_string.internal_op_deref_const_6bcd5().base),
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
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(snapshot_space::kOld),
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
            SerializerDeserializer_BytecodeValueEncoder_0_0_3_SnapshotSpace::Encode_SnapshotSpace(snapshot_space::kOld),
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
            HeapObject::address(sync_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .wrapping_add(kTaggedSize as usize) as *const u8,
            kStringPayloadSlots.wrapping_mul(kTaggedSize as u32) as usize,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut untrusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(vector_JsType);
        CodeCacheUntrustedSectionTest::ProduceCodeCache(&raw mut cache, this as *mut CodeCacheUntrustedSectionTest);
        let _cache = rt::guard(&raw mut cache);
        vector_JsType::__Cr_resize_usize_cfbe3(&raw mut cache, SerializedCodeData::kHeaderSize as usize);
        let mut trusted = SnapshotByteSink::new();
        let _trusted = rt::guard(&raw mut trusted);
        SnapshotByteSink::PutUint30(&raw mut trusted, 0, rt::EMPTY.as_ptr());
        SnapshotByteSink::Put(&raw mut trusted, SerializerDeserializer::kSynchronize, rt::EMPTY.as_ptr());
        while !IsAligned_usize_isize(vector_JsType::size(SnapshotByteSink::data(&raw const trusted)), kPointerAlignment)
        {
            SnapshotByteSink::Put(&raw mut trusted, SerializerDeserializer::kNop, rt::EMPTY.as_ptr());
        }
        vector_JsType::__Cr_insert_T_T_T_542_3e311(
            &raw mut cache,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut cache)),
            vector_JsType::begin_const(SnapshotByteSink::data(&raw const trusted)),
            vector_JsType::end_const(SnapshotByteSink::data(&raw const trusted)),
        );
        SetHeaderValue(
            &raw mut cache,
            SerializedData::kTrustedPayloadLengthOffset,
            vector_JsType::size(SnapshotByteSink::data(&raw const trusted)) as u32,
        );
        vector_JsType::__Cr_insert_T_T_T_542_3e311(
            &raw mut cache,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut cache)),
            vector_JsType::begin_const(SnapshotByteSink::data(&raw const untrusted)),
            vector_JsType::end_const(SnapshotByteSink::data(&raw const untrusted)),
        );
        vector_JsType::insert___wrap_iter_const_u8_ptr_usize_u8_ref(
            &raw mut cache,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut cache)),
            3,
            &SerializerDeserializer::kNop,
        );
        while !IsAligned_usize_isize(vector_JsType::size(&raw const cache), kPointerAlignment) {
            vector_JsType::__Cr_push_back_T_780bf(&raw mut cache, SerializerDeserializer::kNop);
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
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
                                    Map::set_instance_type(
                                        custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        instance_types::NAME_DICTIONARY_TYPE,
                                    );
                                    RootsTable::slot(
                                        Isolate::roots_table(
                                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                            ),
                                        ),
                                        root_index::kRegExpMultipleCache,
                                    )
                                    .store(Tagged_Object::new_TaggedImpl_1_usize(
                                        custom_map.internal_op_deref_const_6bcd5().base.base,
                                    ));
                                    let sync = SynchronizationPointSupport::Get();
                                    let kTimeout = TimeDelta { delta_: 10000000 };
                                    {
                                        rt::temp!(t_2, string);
                                        string::ctor_0(t_2.p(), c"MakeThinString".as_ptr(), rt::zeroed!(allocator<i8>));
                                        SynchronizationPointSupport::RequestBlockAt(sync, t_2.live(), kTimeout);
                                    }
                                    let mut task = unique_ptr_ConsumeCodeCacheTask::new_165(
                                        ScriptCompiler::StartConsumingCodeCache(
                                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                            ),
                                            make_unique_CachedData_0(
                                                vector_JsType::data(&raw mut cache),
                                                vector_JsType::size(&raw const cache) as i32,
                                                ScriptCompiler_CachedData::BufferNotOwned,
                                            ),
                                        ),
                                    );
                                    let _task = rt::guard(&raw mut task);
                                    rt::check!(
                                        !op_eq::<
                                            ScriptCompiler_ConsumeCodeCacheTask,
                                            __Cr_default_delete_b7b17<ScriptCompiler_ConsumeCodeCacheTask>,
                                        >(
                                            task, std::ptr::null_mut::<rt::c_void>()
                                        ),
                                        V8_Fatal,
                                        c"(task) != nullptr"
                                    );
                                    rt::local!(thread, CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test_TestBody_DeserializeThread);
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
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"MakeThinString".as_ptr(),
                                                __size_: 14,
                                                _of: std::marker::PhantomData
                                            },
                                            kTimeout
                                        ),
                                        V8_Fatal,
                                        c"sync->WaitUntilBlocked(\"MakeThinString\", kTimeout)"
                                    );
                                    Map::set_instance_type(
                                        custom_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                        instance_types::JS_MAP_TYPE,
                                    );
                                    rt::check!(
                                        SynchronizationPointSupport::Resume(
                                            sync,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"MakeThinString".as_ptr(),
                                                __size_: 14,
                                                _of: std::marker::PhantomData
                                            }
                                        ),
                                        V8_Fatal,
                                        c"sync->Resume(\"MakeThinString\")"
                                    );
                                    ParkingThread::ParkedJoin_LocalIsolate_ptr(
                                        thread as *mut ParkingThread,
                                        Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<
                                            WithIsolateMixin_TestWithPlatform,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        string::ctor_0(t_1.p(), c"CodeCacheUntrustedSectionTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    379,
                );
                t_2.live()
            },
            GetTypeId_CodeCacheUntrustedSectionTest(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                379,
            ),
            __Cr_unique_ptr_ba9f_7ba9f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test>>(
                    TestFactoryImpl::<CodeCacheUntrustedSectionTest_OffThreadRehashJSMap_Test>::internal_new_1bf4d(),
                );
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
        unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_768c3(&raw mut (*this).task_);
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
