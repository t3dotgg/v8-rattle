// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/code-cache-unittest.cc

use crate::instance_types;
use crate::include::{v8_container, v8_object};
use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, MB};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{ExternalOneByteStringResource, Integer, Name, String};
use crate::include::v8_script::{
    BufferPolicy, CachedData, ConsumeCodeCacheTask, NoCacheReason, ScriptCompiler, ScriptCompilerSource, UnboundScript,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::search;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrCachedData, UniquePtrCodeCacheTrustedSectionTestInSandboxBaselineCodeTest,
    UniquePtrCodeCacheTrustedSectionTestInSandboxBuiltinCodeTest,
    UniquePtrCodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest,
    UniquePtrCodeCacheTrustedSectionTestInSandboxInterpreterDataTest,
    UniquePtrCodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest,
    UniquePtrCodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest,
    UniquePtrCodeCacheUntrustedSectionTestDisallowedSpacesTest,
    UniquePtrCodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest,
    UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest,
    UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringTest,
    UniquePtrCodeCacheUntrustedSectionTestOffThreadRehashJSMapTest,
    UniquePtrCodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest,
    UniquePtrCodeCacheUntrustedSectionTestTrustedBytecodesTest,
    UniquePtrCodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest,
    UniquePtrCodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest, UniquePtrConsumeCodeCacheTask,
    UniquePtrDeathTest, allocator, default_delete, eq_unique_ptr, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorU8VectorAllocator, VectorWasmType};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitFieldCodeKind;
use crate::src::base::logging::{check, check_eq_3, check_ge, cmp_eq_impl, v8_fatal};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::vector_of;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{
    AllocationType, CPP_HEAP_POINTER_SLOT_SIZE, MAX_UINT8, POINTER_ALIGNMENT, RELAXED_STORE, TAGGED_SIZE,
};
use crate::src::copies::base::macros::is_aligned_usize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, handle, indirect_handle_with_isolate};
use crate::src::heap::factory::Factory;
use crate::src::heap::parked_scope::ParkingThread;
use crate::src::objects::string;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::{HeapObject, is_seq_one_byte_string_heap_object};
use crate::src::objects::js_collection::JSMap;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::ExternalOneByteString;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::code_serializer::{CodeSerializer, SerializedCodeData};
use crate::src::snapshot::references::SnapshotSpace;
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializerBytecode, SerializerDeserializerBytecodeValueEncoderNewObject,
};
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::snapshot_utils::checksum;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::algorithm::copy_u8;
use crate::test_::unittests::copies::lib::memory::make_unique_0_cached_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_code_cache_trusted_section_test, get_type_id_code_cache_untrusted_section_test,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    StaticOneByteResource, WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

// In official builds we drop the message in CHECK so we cannot check for it in
// these tests.

pub static SOURCE: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"function f() { return 42; }; f();"));

pub unsafe fn set_header_value(data: *mut VectorWasmType, offset: u32, value: u32) {
    write_little_endian_value::<u32>(VectorWasmType::data(data).offset(offset as isize) as usize, value);
}

pub unsafe fn untrusted_section_offset(data: *const VectorWasmType) -> u32 {
    SerializedCodeData::HEADER_SIZE.wrapping_add(read_little_endian_value::<u32>(
        VectorWasmType::data_const(data).offset(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET as isize) as usize,
    ))
}

/// Updates the payload length and the checksum after changing the payload.
pub unsafe fn update_header(data: *mut VectorWasmType) {
    let payload =
        vector_of::<VectorWasmType, u8>(data).sub_vector_from(SerializedCodeData::HEADER_SIZE as usize).to_u8_vector();
    set_header_value(data, SerializedData::PAYLOAD_LENGTH_OFFSET, payload.size() as u32);
    set_header_value(data, SerializedCodeData::CHECKSUM_OFFSET, checksum(payload));
}

/// Returns a BytecodeWrapper that refers to the trusted export at |index|, as
/// the serializer encodes it.
pub unsafe fn bytecode_wrapper_with_export(ret: *mut VectorWasmType, index: u32) {
    rt::scoped!(SnapshotByteSink, object = SnapshotByteSink::new());
    SnapshotByteSink::put(
        &raw mut object,
        SerializerDeserializerBytecodeValueEncoderNewObject::encode_new_object(SnapshotSpace::Old),
        rt::EMPTY.as_ptr(),
    );
    SnapshotByteSink::put(&raw mut object, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
    SnapshotByteSink::put_uint30(&raw mut object, RootIndex::BytecodeWrapperMap as u32, rt::EMPTY.as_ptr());
    SnapshotByteSink::put(&raw mut object, SerializerDeserializer::TRUSTED_POINTER_PREFIX, rt::EMPTY.as_ptr());
    SnapshotByteSink::put(&raw mut object, SerializerDeserializer::TRUSTED_EXPORT_REF, rt::EMPTY.as_ptr());
    SnapshotByteSink::put_uint30(&raw mut object, index, rt::EMPTY.as_ptr());
    VectorWasmType::construct_copy_vector(ret, SnapshotByteSink::data(&raw const object));
}

/// Corrupted in-sandbox objects must not make the code serializer put arbitrary
/// trusted objects or external pointers into the trusted section.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
    pub sfi: Handle<SharedFunctionInfo>,
    pub name: Handle<HeapObject>,
}

impl CodeCacheTrustedSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_TRUSTED_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).sfi = Handle::<SharedFunctionInfo>::new();
        (*this).name = Handle::<HeapObject>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    /// Compiles kSource. The script name is an in-sandbox object that the code
    /// serializer visits.
    #[inline]
    pub unsafe fn compile(this: *mut Self) {
        rt::local!(origin, ScriptOrigin);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_n(t.p(), 256, b'n' as i8, rt::zeroed!(allocator<i8>));
            ScriptOrigin::construct(
                origin,
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    <basic_string<i8>>::c_str(t.live()),
                )),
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
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, SOURCE.p() as *const i8), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        (*this).sfi = indirect_handle_with_isolate::<SharedFunctionInfo>(Utils::open_direct_handle_unbound_script(Local::<UnboundScript>::deref(&MaybeLocal::<UnboundScript>::to_local_checked(&mut ScriptCompiler::compile_unbound_script(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut source, ScriptCompiler::NO_COMPILE_OPTIONS, NoCacheReason::NoCacheNoReason)))), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        (*this).name = handle::<TaggedHeapObject, HeapObject>(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(Script::name(cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script((*this).sfi.arrow().arrow())).arrow())), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
    }

    #[inline]
    pub unsafe fn serialize(this: *mut Self) -> *mut CachedData {
        CodeSerializer::serialize(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), (*this).sfi)
    }

    /// Serializes with the script name disguised as an object with |map|.
    #[inline]
    pub unsafe fn serialize_with_name_map(this: *mut Self, map: Tagged<Map>) -> *mut CachedData {
        HeapObject::set_map_word((*this).name.arrow_heap_object().arrow(), map, RELAXED_STORE);
        Self::serialize(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub set_up: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub tear_down: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub test_body: unsafe fn(*mut CodeCacheTrustedSectionTest),
    pub setup: unsafe fn(*mut CodeCacheTrustedSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_VTABLE: rt::Const<(rt::VTable<CodeCacheTrustedSectionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeCacheTrustedSectionTestVtable {
            destroy: CodeCacheTrustedSectionTest::destroy,
            delete: |p0| unsafe {
                CodeCacheTrustedSectionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxBaselineCodeTest {
    pub base: CodeCacheTrustedSectionTest,
}

impl CodeCacheTrustedSectionTestInSandboxBaselineCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ name_->WriteField<uint32_t>( Code::kFlagsOffset, Code::KindField::encode(CodeKind::BASELINE)); SerializeWithNameMap(ReadOnlyRoots(i_isolate()).code_map()); }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"OutsideSandbox".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 133, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                HeapObject::write_field::<u32>(
                                    (*this).base.name.arrow_heap_object().arrow(),
                                    Code::FLAGS_OFFSET as usize,
                                    BitFieldCodeKind::encode_code_kind(CodeKind::BASELINE),
                                );
                                CodeCacheTrustedSectionTest::serialize_with_name_map(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    <Tagged<Map>>::from_tagged_read_only(
                                        ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        ))
                                        .code_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        133,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheTrustedSectionTestInSandboxBaselineCodeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheTrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InSandboxBaselineCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_trusted_section_test(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                125,
            ),
            UniquePtrCodeCacheTrustedSectionTestInSandboxBaselineCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheTrustedSectionTestInSandboxBaselineCodeTest>>(TestFactoryImplVtable::<CodeCacheTrustedSectionTestInSandboxBaselineCodeTest>::new_code_cache_trusted_section_test_in_sandbox_baseline_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTestInSandboxBaselineCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheTrustedSectionTest::construct(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BASELINE_CODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheTrustedSectionTest::destroy(this as *mut CodeCacheTrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxBaselineCodeTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBaselineCodeTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBaselineCodeTest),
    pub set_up: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBaselineCodeTest),
    pub tear_down: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBaselineCodeTest),
    pub test_body: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBaselineCodeTest),
    pub setup:
        unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBaselineCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BASELINE_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTestInSandboxBaselineCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxBaselineCodeTestVtable {
        destroy: CodeCacheTrustedSectionTestInSandboxBaselineCodeTest::destroy,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTestInSandboxBaselineCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheTrustedSectionTestInSandboxBaselineCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest {
    pub base: CodeCacheTrustedSectionTest,
}

impl CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ name_->WriteField<uint32_t>(Code::kFlagsOffset, Code::KindField::encode(CodeKind::BUILTIN)); SerializeWithNameMap(ReadOnlyRoots(i_isolate()).code_map()); }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"OutsideSandbox".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 144, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                HeapObject::write_field::<u32>(
                                    (*this).base.name.arrow_heap_object().arrow(),
                                    Code::FLAGS_OFFSET as usize,
                                    BitFieldCodeKind::encode_code_kind(CodeKind::BUILTIN),
                                );
                                CodeCacheTrustedSectionTest::serialize_with_name_map(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    <Tagged<Map>>::from_tagged_read_only(
                                        ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        ))
                                        .code_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        144,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_in_sandbox_builtin_code_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheTrustedSectionTestInSandboxBuiltinCodeTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheTrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InSandboxBuiltinCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_trusted_section_test(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                136,
            ),
            UniquePtrCodeCacheTrustedSectionTestInSandboxBuiltinCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest>>(TestFactoryImplVtable::<CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest>::new_code_cache_trusted_section_test_in_sandbox_builtin_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheTrustedSectionTest::construct(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheTrustedSectionTest::destroy(this as *mut CodeCacheTrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxBuiltinCodeTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest),
    pub set_up: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest),
    pub tear_down: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest),
    pub test_body: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest),
    pub setup:
        unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTestInSandboxBuiltinCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxBuiltinCodeTestVtable {
        destroy: CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest::destroy,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxInterpreterDataTest {
    pub base: CodeCacheTrustedSectionTest,
}

impl CodeCacheTrustedSectionTestInSandboxInterpreterDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            flag_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).interpreted_frames_native_stack, true)
        );
        CodeCacheTrustedSectionTest::compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"SerializeWithNameMap(ReadOnlyRoots(i_isolate()).interpreter_data_map())".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"OutsideSandbox".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheTrustedSectionTest::serialize_with_name_map(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    <Tagged<Map>>::from_tagged_read_only(
                                        ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        ))
                                        .interpreter_data_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        152,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_in_sandbox_interpreter_data_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheTrustedSectionTestInSandboxInterpreterDataTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheTrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InSandboxInterpreterData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_trusted_section_test(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrCodeCacheTrustedSectionTestInSandboxInterpreterDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheTrustedSectionTestInSandboxInterpreterDataTest>>(TestFactoryImplVtable::<CodeCacheTrustedSectionTestInSandboxInterpreterDataTest>::new_code_cache_trusted_section_test_in_sandbox_interpreter_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTestInSandboxInterpreterDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheTrustedSectionTest::construct(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheTrustedSectionTest::destroy(this as *mut CodeCacheTrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxInterpreterDataTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxInterpreterDataTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxInterpreterDataTest),
    pub set_up: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxInterpreterDataTest),
    pub tear_down: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxInterpreterDataTest),
    pub test_body: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxInterpreterDataTest),
    pub setup:
        unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxInterpreterDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTestInSandboxInterpreterDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxInterpreterDataTestVtable {
        destroy: CodeCacheTrustedSectionTestInSandboxInterpreterDataTest::destroy,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTestInSandboxInterpreterDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheTrustedSectionTestInSandboxInterpreterDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest {
    pub base: CodeCacheTrustedSectionTest,
}

impl CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"SerializeWithNameMap(ReadOnlyRoots(i_isolate()).bytecode_array_map())".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"OutsideSandbox".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheTrustedSectionTest::serialize_with_name_map(
                                    this as *mut CodeCacheTrustedSectionTest,
                                    <Tagged<Map>>::from_tagged_read_only(
                                        ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        ))
                                        .bytecode_array_map(),
                                    ),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        159,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_in_sandbox_exposed_trusted_object_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheTrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InSandboxExposedTrustedObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_trusted_section_test(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrCodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest>>(TestFactoryImplVtable::<CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest>::new_code_cache_trusted_section_test_in_sandbox_exposed_trusted_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheTrustedSectionTest::construct(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheTrustedSectionTest::destroy(this as *mut CodeCacheTrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest),
    pub set_up: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest),
    pub tear_down: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest),
    pub test_body: unsafe fn(*mut CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest),
    pub setup: unsafe fn(
        *mut CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTestVtable {
        destroy: CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest::destroy,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The address of the Foreign is a known external reference, but its tag must
/// not be in a code cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest {
    pub base: CodeCacheTrustedSectionTest,
}

impl CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        CodeCacheTrustedSectionTest::compile(this as *mut CodeCacheTrustedSectionTest);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ Cast<Script>(sfi_->script()) ->set_name(*i_isolate()->factory()->NewForeign<kGenericForeignTag>( ExternalReference::isolate_address(i_isolate()).address())); Serialize(); }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"kSerializableExternalPointerTags".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 173, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                Script::set_name(cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script((*this).base.sfi.arrow().arrow())).arrow(), TaggedObject::from_tagged_impl(Factory::new_foreign::<77>(Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), ExternalReference::address(&ExternalReference::isolate_address_with_isolate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))), AllocationType::Young).deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                                CodeCacheTrustedSectionTest::serialize(this as *mut CodeCacheTrustedSectionTest);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        173,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_non_serializable_external_pointer_tag_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheTrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"NonSerializableExternalPointerTag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_trusted_section_test(),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrCodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest>>(TestFactoryImplVtable::<CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest>::new_code_cache_trusted_section_test_non_serializable_external_pointer_tag_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheTrustedSectionTest::construct(this as *mut CodeCacheTrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // The address of the Foreign is a known external reference, but its tag must
        // not be in a code cache.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheTrustedSectionTest::destroy(this as *mut CodeCacheTrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest),
    pub delete: unsafe fn(*mut CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest),
    pub set_up: unsafe fn(*mut CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest),
    pub tear_down: unsafe fn(*mut CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest),
    pub test_body: unsafe fn(*mut CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest),
    pub setup: unsafe fn(
        *mut CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTestVtable {
        destroy: CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest::destroy,
        delete: |p0| unsafe {
            CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Out-of-bounds indices into the deserializer's vectors are caught by the
/// libc++ hardening, which crashes without a message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodeCacheUntrustedSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn produce_code_cache(ret: *mut VectorWasmType, this: *mut Self) {
        CompilationCache::disable_script_and_eval(Isolate::compilation_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, SOURCE.p() as *const i8), std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        rt::scoped!(
            UniquePtrCachedData,
            cache =
                UniquePtrCachedData::with_p(ScriptCompiler::create_code_cache(
                    MaybeLocal::<UnboundScript>::to_local_checked(
                        &mut ScriptCompiler::compile_unbound_script(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            &raw mut source,
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                            NoCacheReason::NoCacheNoReason
                        )
                    )
                ))
        );
        VectorWasmType::construct_with_first_first_5::<*const u8>(
            ret,
            (*cache.arrow()).data,
            (*cache.arrow()).data.offset((*cache.arrow()).length as isize),
        );
    }

    /// Returns a code cache for kSource whose untrusted section is replaced by
    /// |root|.
    #[inline]
    pub unsafe fn make_code_cache(ret: *mut VectorWasmType, this: *mut Self, root: *const SnapshotByteSink) {
        Self::produce_code_cache(ret, this);
        let _data = rt::guard(ret);
        VectorWasmType::resize_usize_4(ret, untrusted_section_offset(ret) as usize);
        VectorWasmType::insert_with_last_str___wrap_iter_2(
            ret,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
            VectorWasmType::begin_const(SnapshotByteSink::data(root)),
            VectorWasmType::end_const(SnapshotByteSink::data(root)),
        );
        // End of the root's deferred objects and of the untrusted section.
        VectorWasmType::insert_str_usize(
            ret,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
            2,
            &SerializerDeserializer::SYNCHRONIZE,
        );
        // Padding as added by Serializer::pad.
        VectorWasmType::insert_str_usize(
            ret,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(ret)),
            3,
            &SerializerDeserializer::NOP,
        );
        while !is_aligned_usize_isize(VectorWasmType::size(ret), POINTER_ALIGNMENT) {
            VectorWasmType::push_back_move_move_4(ret, SerializerDeserializer::NOP);
        }
        update_header(ret);
        core::mem::forget(_data);
    }

    #[inline]
    pub unsafe fn consume(this: *mut Self, data: *const VectorWasmType) {
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::new(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, SOURCE.p() as *const i8), {
            let p = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(p, VectorWasmType::data_const(data), VectorWasmType::size(data) as i32, BufferPolicy::BufferNotOwned);
            p
        }, std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        use_2!(Use::new::<MaybeLocal<UnboundScript>>(&mut ScriptCompiler::compile_unbound_script(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ),
            &raw mut source,
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason
        )));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTest),
    pub setup: unsafe fn(*mut CodeCacheUntrustedSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_VTABLE: rt::Const<(rt::VTable<CodeCacheUntrustedSectionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeCacheUntrustedSectionTestVtable {
            destroy: CodeCacheUntrustedSectionTest::destroy,
            delete: |p0| unsafe {
                CodeCacheUntrustedSectionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, RootsTable::ENTRIES_COUNT as u32, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::make_code_cache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"kEntriesCount".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        222,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_root_index_out_of_bounds_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RootIndexOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                216,
            ),
            UniquePtrCodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest>::new_code_cache_untrusted_section_test_root_index_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest),
    pub setup:
        unsafe fn(*mut CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTestVtable {
        destroy: CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // kSource has no external references.
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::TRUSTED_EXTERNAL_REF, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, 0, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::make_code_cache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        231,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_external_reference_index_out_of_bounds_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ExternalReferenceIndexOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrCodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest>::new_code_cache_untrusted_section_test_external_reference_index_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTestVtable {
        destroy: CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::OFF_HEAP_BACKING_STORE, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint32(&raw mut untrusted, 1024, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::make_code_cache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"byte_length".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        240,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_backing_store_longer_than_section_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"BackingStoreLongerThanSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrCodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest>::new_code_cache_untrusted_section_test_backing_store_longer_than_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest),
    pub setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTestVtable {
        destroy: CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::produce_code_cache(&raw mut cache, this as *mut CodeCacheUntrustedSectionTest);
        let _cache = rt::guard(&raw mut cache);
        // The wrapper of the top-level bytecode, which is export 0.
        rt::object!(VectorWasmType, wrapper = bytecode_wrapper_with_export(0));
        let it = search::<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>(
            VectorWasmType::begin(&raw mut cache).add(untrusted_section_offset(&raw const cache) as isize),
            VectorWasmType::end(&raw mut cache),
            VectorWasmType::begin(wrapper),
            VectorWasmType::end(wrapper),
        );
        check!(!eq_wrap_iter::<u8>(it, VectorWasmType::end(&raw mut cache)), c"it != cache.end()");
        // Out of bounds, and encoded in one byte like 0.
        rt::object!(VectorWasmType, out_of_bounds = bytecode_wrapper_with_export(63));
        check_eq_3!(
            VectorWasmType::size(out_of_bounds),
            VectorWasmType::size(wrapper),
            c"out_of_bounds.size() == wrapper.size()"
        );
        copy_u8(VectorWasmType::begin(out_of_bounds), VectorWasmType::end(out_of_bounds), it);
        update_header(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        255,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_trusted_export_index_out_of_bounds_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TrustedExportIndexOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrCodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest>::new_code_cache_untrusted_section_test_trusted_export_index_out_of_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTestVtable {
        destroy: CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Untrusted references are only valid in the trusted section, so there are no
/// objects to refer to yet.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::UNTRUSTED_REF, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, 0, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::make_code_cache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const untrusted,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        265,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_untrusted_ref_in_untrusted_section_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"UntrustedRefInUntrustedSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                260,
            ),
            UniquePtrCodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest>::new_code_cache_untrusted_section_test_untrusted_ref_in_untrusted_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Untrusted references are only valid in the trusted section, so there are no
        // objects to refer to yet.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest),
    pub setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTestVtable {
        destroy: CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestDisallowedSpacesTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestDisallowedSpacesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::scoped!(VectorU8VectorAllocator, caches = VectorU8VectorAllocator::new());
        {
            let mut t = rt::room!([SnapshotSpace; 2]);
            *(&raw mut t as *mut SnapshotSpace) = SnapshotSpace::Trusted;
            *(&raw mut t as *mut SnapshotSpace).add(1) = SnapshotSpace::Code;
            let range = initializer_list::<SnapshotSpace> { __begin: &raw mut t as *const SnapshotSpace, __size: 2 };
            for space in rt::values(range.begin(), range.end()) {
                rt::scoped!(SnapshotByteSink, object = SnapshotByteSink::new());
                SnapshotByteSink::put(
                    &raw mut object,
                    SerializerDeserializerBytecodeValueEncoderNewObject::encode_new_object(space),
                    rt::EMPTY.as_ptr(),
                );
                SnapshotByteSink::put(&raw mut object, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
                SnapshotByteSink::put_uint30(&raw mut object, RootIndex::FixedArrayMap as u32, rt::EMPTY.as_ptr());
                SnapshotByteSink::put_uint30(&raw mut object, 2, rt::EMPTY.as_ptr());
                {
                    rt::temp!(t_2, VectorWasmType);
                    CodeCacheUntrustedSectionTest::make_code_cache(
                        t_2.p(),
                        this as *mut CodeCacheUntrustedSectionTest,
                        &raw const object,
                    );
                    VectorU8VectorAllocator::push_back_move(&raw mut caches, t_2.live());
                }
            }
        }
        // Allocated in read-only space.
        rt::scoped!(SnapshotByteSink, meta_map = SnapshotByteSink::new());
        SnapshotByteSink::put(&raw mut meta_map, SerializerDeserializer::NEW_CONTEXTLESS_META_MAP, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut meta_map, instance_types::MAP_TYPE as u32, rt::EMPTY.as_ptr());
        {
            rt::temp!(t, VectorWasmType);
            CodeCacheUntrustedSectionTest::make_code_cache(
                t.p(),
                this as *mut CodeCacheUntrustedSectionTest,
                &raw const meta_map,
            );
            VectorU8VectorAllocator::push_back_move(&raw mut caches, t.live());
        }
        for cache in rt::each(
            VectorU8VectorAllocator::begin(&raw mut caches).__i,
            VectorU8VectorAllocator::end(&raw mut caches).__i,
        ) {
            loop {
                if jump == 0 && always_true() {
                    let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                    if {
                        rt::temp!(t, MatcherString);
                        !DeathTest::create(
                            c"Consume(cache)".as_ptr(),
                            {
                                make_death_test_matcher(t.p(), c"AllocationType::kOld".as_ptr());
                                t.live()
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
                        let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                        match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                            gtest_dt,
                        )) {
                            TestRole::OVERSEE_TEST => {
                                if !DeathTestImpl::passed(
                                    gtest_dt as *mut DeathTestImpl,
                                    exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                                ) {
                                    jump = 1;
                                    continue;
                                }
                            }
                            TestRole::EXECUTE_TEST => {
                                let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                if always_true() {
                                    CodeCacheUntrustedSectionTest::consume(
                                        this as *mut CodeCacheUntrustedSectionTest,
                                        cache,
                                    );
                                }
                                DeathTestImpl::abort(
                                    gtest_dt as *mut DeathTestImpl,
                                    DeathTestAbortReason::TEST_DID_NOT_DIE,
                                );
                            }
                        }
                    }
                } else {
                    jump = 0;
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                            285,
                            DeathTest::last_message(),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
                break;
            }
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_disallowed_spaces_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestDisallowedSpacesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DisallowedSpaces".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrCodeCacheUntrustedSectionTestDisallowedSpacesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestDisallowedSpacesTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestDisallowedSpacesTest>::new_code_cache_untrusted_section_test_disallowed_spaces_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestDisallowedSpacesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestDisallowedSpacesTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestDisallowedSpacesTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestDisallowedSpacesTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestDisallowedSpacesTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestDisallowedSpacesTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestDisallowedSpacesTest),
    pub setup: unsafe fn(*mut CodeCacheUntrustedSectionTestDisallowedSpacesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestDisallowedSpacesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestDisallowedSpacesTestVtable {
        destroy: CodeCacheUntrustedSectionTestDisallowedSpacesTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestDisallowedSpacesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestDisallowedSpacesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestTrustedBytecodesTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestTrustedBytecodesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut i: i32 = 0;
        while i <= MAX_UINT8 {
            'next: {
                let bytecode = i as SerializerDeserializerBytecode;
                if !SerializerDeserializer::is_trusted_bytecode(bytecode) {
                    break 'next;
                }
                rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
                SnapshotByteSink::put(&raw mut untrusted, bytecode, rt::EMPTY.as_ptr());
                let mut cache = rt::room!(VectorWasmType);
                CodeCacheUntrustedSectionTest::make_code_cache(
                    &raw mut cache,
                    this as *mut CodeCacheUntrustedSectionTest,
                    &raw const untrusted,
                );
                let _cache = rt::guard(&raw mut cache);
                loop {
                    if jump == 0 && always_true() {
                        let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                        if {
                            rt::temp!(t, MatcherString);
                            !DeathTest::create(
                                c"Consume(cache)".as_ptr(),
                                {
                                    make_death_test_matcher(t.p(), c"InTrustedSection".as_ptr());
                                    t.live()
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
                            let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                            match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(
                                gtest_dt,
                            )) {
                                TestRole::OVERSEE_TEST => {
                                    if !DeathTestImpl::passed(
                                        gtest_dt as *mut DeathTestImpl,
                                        exited_unsuccessfully(ForkingDeathTest::wait(
                                            gtest_dt as *mut ForkingDeathTest,
                                        )),
                                    ) {
                                        jump = 1;
                                        continue;
                                    }
                                }
                                TestRole::EXECUTE_TEST => {
                                    let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                                    if always_true() {
                                        CodeCacheUntrustedSectionTest::consume(
                                            this as *mut CodeCacheUntrustedSectionTest,
                                            &raw const cache,
                                        );
                                    }
                                    DeathTestImpl::abort(
                                        gtest_dt as *mut DeathTestImpl,
                                        DeathTestAbortReason::TEST_DID_NOT_DIE,
                                    );
                                }
                            }
                        }
                    } else {
                        jump = 0;
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                                297,
                                DeathTest::last_message(),
                            );
                            AssertHelper::assign(t_2.live(), a);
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

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_trusted_bytecodes_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestTrustedBytecodesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TrustedBytecodes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrCodeCacheUntrustedSectionTestTrustedBytecodesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestTrustedBytecodesTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestTrustedBytecodesTest>::new_code_cache_untrusted_section_test_trusted_bytecodes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeCacheUntrustedSectionTestTrustedBytecodesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestTrustedBytecodesTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedBytecodesTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedBytecodesTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedBytecodesTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedBytecodesTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedBytecodesTest),
    pub setup: unsafe fn(*mut CodeCacheUntrustedSectionTestTrustedBytecodesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestTrustedBytecodesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestTrustedBytecodesTestVtable {
        destroy: CodeCacheUntrustedSectionTestTrustedBytecodesTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestTrustedBytecodesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestTrustedBytecodesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadExternalStringTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestOffThreadExternalStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            stress_background_compile =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_background_compile, true)
        );
        let live_external = MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                StaticOneByteResource::new(EXTERNAL_DATA.p() as *const i8),
            ) as *mut ExternalOneByteStringResource,
        ));
        let resource_handle = HeapObject::read_field::<u32>(
            Utils::open_direct_handle_string(Local::<String>::deref(&raw const live_external)).arrow().arrow().arrow()
                as *const HeapObject,
            Internals::STRING_RESOURCE_OFFSET as usize,
        );
        let payload_slots = (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32;
        const { assert!(size_of::<ExternalOneByteString>() % TAGGED_SIZE as usize == 0) };
        const { assert!(CPP_HEAP_POINTER_SLOT_SIZE == TAGGED_SIZE) };
        const { assert!(Internals::STRING_RESOURCE_OFFSET >= TAGGED_SIZE) };
        const { assert!(Internals::STRING_RESOURCE_OFFSET % TAGGED_SIZE == 0) };
        let mut payload: [u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize] =
            [0; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize];
        payload[1] = (size_of::<[i8; 6]>() - 1) as u32;
        payload[2] = resource_handle;
        rt::scoped!(SnapshotByteSink, extra_object = SnapshotByteSink::new());
        SnapshotByteSink::put(
            &raw mut extra_object,
            SerializerDeserializerBytecodeValueEncoderNewObject::encode_new_object(SnapshotSpace::Old),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut extra_object, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(
            &raw mut extra_object,
            RootIndex::ExternalOneByteStringMap as u32,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut extra_object, SerializerDeserializer::VARIABLE_RAW_DATA, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut extra_object, payload_slots, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_raw(
            &raw mut extra_object,
            &raw mut payload as *const u8,
            size_of::<[u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize]>(),
            rt::EMPTY.as_ptr(),
        );
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::make_code_cache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const extra_object,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"is_main_thread()".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        340,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_off_thread_external_string_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OffThreadExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                301,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                301,
            ),
            UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestOffThreadExternalStringTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestOffThreadExternalStringTest>::new_code_cache_untrusted_section_test_off_thread_external_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EXTERNAL_DATA: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"hello"));

impl CodeCacheUntrustedSectionTestOffThreadExternalStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadExternalStringTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringTest),
    pub setup:
        unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestOffThreadExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestOffThreadExternalStringTestVtable {
        destroy: CodeCacheUntrustedSectionTestOffThreadExternalStringTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestOffThreadExternalStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestOffThreadExternalStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            stress_background_compile =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_background_compile, true)
        );
        Factory::internalize_utf8_string(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            basic_string_view::<i8, CharTraitsI8>::from_s(TEST_BODY_EXTERNAL_DATA.p() as *const i8),
        );
        let live_external = MaybeLocal::<String>::to_local_checked(&mut String::new_external_one_byte(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                StaticOneByteResource::new(TEST_BODY_EXTERNAL_DATA.p() as *const i8),
            ) as *mut ExternalOneByteStringResource,
        ));
        let raw_live = Utils::open_direct_handle_string(Local::<String>::deref(&raw const live_external));
        let payload_slots = (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32;
        let mut payload: [u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize] =
            [0; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize];
        rt::memcpy_inline(
            &raw mut payload as *mut rt::c_void,
            HeapObject::address(raw_live.arrow().arrow().arrow() as *const HeapObject)
                .wrapping_add(TAGGED_SIZE as usize) as *const rt::c_void,
            size_of::<[u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize]>(),
        );
        rt::scoped!(SnapshotByteSink, extra_object = SnapshotByteSink::new());
        SnapshotByteSink::put(
            &raw mut extra_object,
            SerializerDeserializerBytecodeValueEncoderNewObject::encode_new_object(SnapshotSpace::Old),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut extra_object, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(
            &raw mut extra_object,
            RootIndex::ExternalInternalizedOneByteStringMap as u32,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut extra_object, SerializerDeserializer::VARIABLE_RAW_DATA, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut extra_object, payload_slots, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_raw(
            &raw mut extra_object,
            &raw mut payload as *const u8,
            size_of::<[u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize]>(),
            rt::EMPTY.as_ptr(),
        );
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::make_code_cache(
            &raw mut cache,
            this as *mut CodeCacheUntrustedSectionTest,
            &raw const extra_object,
        );
        let _cache = rt::guard(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"Consume(cache)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"is_main_thread()".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                CodeCacheUntrustedSectionTest::consume(
                                    this as *mut CodeCacheUntrustedSectionTest,
                                    &raw const cache,
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        376,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_off_thread_external_string_make_thin_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OffThreadExternalStringMakeThin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                343,
            ),
            UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest>::new_code_cache_untrusted_section_test_off_thread_external_string_make_thin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_EXTERNAL_DATA: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"hello"));

impl CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest),
    pub setup: unsafe fn(
        *mut CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTestVtable {
        destroy: CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest {
    pub base: CodeCacheUntrustedSectionTest,
}

impl CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            concurrent_cache_deserialization =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).concurrent_cache_deserialization, true)
        );
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let donor = v8_container::Map::make(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        check!(Maybe::<bool>::from_just_mut(&mut v8_object::Object::create_data_property(Local::<v8_object::Object>::arrow(&donor.as_()), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"rehash_test_prop".as_ptr())), Local::<Value>::from_local_integer(Integer::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)))), c"donor.As<v8::Object>() ->CreateDataProperty(context(), NewString(\"rehash_test_prop\"), v8::Integer::New(isolate(), 1)) .FromJust()");
        let custom_map = DirectHandle::<Map>::with_object(HeapObject::map(cast::<Tagged<JSMap>, TaggedHeapObject, HeapObject, JSMap>(Utils::open_direct_handle_map(Local::<v8_container::Map>::deref(&raw const donor)).deref()).arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let _cmp = cmp_eq_impl(Map::instance_type(custom_map.arrow().arrow().arrow()), instance_types::JS_MAP_TYPE);
        rt::check!(_cmp, v8_fatal, c"custom_map->instance_type() == JS_MAP_TYPE");
        const { assert!(size_of::<JSMap>() == (4 * TAGGED_SIZE) as usize) };
        let size_in_tagged = Map::instance_size_in_words(custom_map.arrow().arrow().arrow());
        check_ge!(size_in_tagged, 4, c"size_in_tagged >= 4");
        let sync_string = DirectHandle::<string::String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            basic_string_view::<i8, CharTraitsI8>::from_s(SYNC_STRING.p() as *const i8),
        ));
        check!(is_seq_one_byte_string_heap_object(sync_string.deref().base), c"IsSeqOneByteString(*sync_string)");
        let string_size_in_tagged: u32 = 6;
        let string_payload_slots: u32 = 5;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        // Deserialized while custom_map has NAME_DICTIONARY_TYPE so it is queued for
        // rehashing, then custom_map is flipped back to JS_MAP_TYPE at the sync
        // point before OffThreadObjectDeserializer::Deserialize calls Rehash().
        SnapshotByteSink::put(
            &raw mut untrusted,
            SerializerDeserializerBytecodeValueEncoderNewObject::encode_new_object(SnapshotSpace::Old),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, RootIndex::RegExpMultipleCache as u32, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, RootIndex::EmptyFixedArray as u32, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, RootIndex::EmptyFixedArray as u32, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, RootIndex::EmptyOrderedHashMap as u32, rt::EMPTY.as_ptr());
        for _ in 4..size_in_tagged {
            SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
            SnapshotByteSink::put_uint30(&raw mut untrusted, RootIndex::UndefinedValue as u32, rt::EMPTY.as_ptr());
        }
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::SYNCHRONIZE, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(
            &raw mut untrusted,
            SerializerDeserializerBytecodeValueEncoderNewObject::encode_new_object(SnapshotSpace::Old),
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::ROOT_ARRAY, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(
            &raw mut untrusted,
            RootIndex::InternalizedOneByteStringMap as u32,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put_uint30(&raw mut untrusted, string_size_in_tagged, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::VARIABLE_RAW_DATA, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_uint30(&raw mut untrusted, string_payload_slots, rt::EMPTY.as_ptr());
        SnapshotByteSink::put_raw(
            &raw mut untrusted,
            HeapObject::address(sync_string.arrow().arrow().arrow() as *const HeapObject)
                .wrapping_add(TAGGED_SIZE as usize) as *const u8,
            (string_payload_slots * TAGGED_SIZE as u32) as usize,
            rt::EMPTY.as_ptr(),
        );
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::SYNCHRONIZE, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(&raw mut untrusted, SerializerDeserializer::SYNCHRONIZE, rt::EMPTY.as_ptr());
        let mut cache = rt::room!(VectorWasmType);
        CodeCacheUntrustedSectionTest::produce_code_cache(&raw mut cache, this as *mut CodeCacheUntrustedSectionTest);
        let _cache = rt::guard(&raw mut cache);
        VectorWasmType::resize_usize_4(&raw mut cache, SerializedCodeData::HEADER_SIZE as usize);
        rt::scoped!(SnapshotByteSink, trusted = SnapshotByteSink::new());
        SnapshotByteSink::put_uint30(&raw mut trusted, 0, rt::EMPTY.as_ptr());
        SnapshotByteSink::put(&raw mut trusted, SerializerDeserializer::SYNCHRONIZE, rt::EMPTY.as_ptr());
        while !is_aligned_usize_isize(
            VectorWasmType::size(SnapshotByteSink::data(&raw const trusted)),
            POINTER_ALIGNMENT,
        ) {
            SnapshotByteSink::put(&raw mut trusted, SerializerDeserializer::NOP, rt::EMPTY.as_ptr());
        }
        VectorWasmType::insert_with_last_str___wrap_iter_2(
            &raw mut cache,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(&raw mut cache)),
            VectorWasmType::begin_const(SnapshotByteSink::data(&raw const trusted)),
            VectorWasmType::end_const(SnapshotByteSink::data(&raw const trusted)),
        );
        set_header_value(
            &raw mut cache,
            SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET,
            VectorWasmType::size(SnapshotByteSink::data(&raw const trusted)) as u32,
        );
        VectorWasmType::insert_with_last_str___wrap_iter_2(
            &raw mut cache,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(&raw mut cache)),
            VectorWasmType::begin_const(SnapshotByteSink::data(&raw const untrusted)),
            VectorWasmType::end_const(SnapshotByteSink::data(&raw const untrusted)),
        );
        VectorWasmType::insert_str_usize(
            &raw mut cache,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(&raw mut cache)),
            3,
            &SerializerDeserializer::NOP,
        );
        while !is_aligned_usize_isize(VectorWasmType::size(&raw const cache), POINTER_ALIGNMENT) {
            VectorWasmType::push_back_move_move_4(&raw mut cache, SerializerDeserializer::NOP);
        }
        update_header(&raw mut cache);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ custom_map->set_instance_type(NAME_DICTIONARY_TYPE); i_isolate() ->roots_table() .slot(RootIndex::kRegExpMultipleCache) .store(*custom_map); auto* sync = base::SynchronizationPointSupport::Get(); constexpr auto kTimeout = base::TimeDelta::FromSeconds(10); sync->RequestBlockAt(\"MakeThinString\", kTimeout); std::unique_ptr<v8::ScriptCompiler::ConsumeCodeCacheTask> task( v8::ScriptCompiler::StartConsumingCodeCache( isolate(), std::make_unique<v8::ScriptCompiler::CachedData>( cache.data(), static_cast<int>(cache.size()), v8::ScriptCompiler::CachedData::BufferNotOwned))); do { if ((__builtin_expect(!!(!((task) != nullptr)), 0))) { V8_Fatal(\"Check failed: %s.\", \"(task) != nullptr\"); } } while (false); DeserializeThread thread(std::move(task)); do { if ((__builtin_expect(!!(!(thread.Start())), 0))) { V8_Fatal(\"Check failed: %s.\", \"thread.Start()\"); } } while (false); do { if ((__builtin_expect(!!(!(sync->WaitUntilBlocked(\"MakeThinString\", kTimeout))), 0))) { V8_Fatal(\"Check failed: %s.\", \"sync->WaitUntilBlocked(\\\"MakeThinString\\\", kTimeout)\"); } } while (false); custom_map->set_instance_type(JS_MAP_TYPE); do { if ((__builtin_expect(!!(!(sync->Resume(\"MakeThinString\"))), 0))) { V8_Fatal(\"Check failed: %s.\", \"sync->Resume(\\\"MakeThinString\\\")\"); } } while (false); thread.ParkedJoin(i_isolate()->main_thread_local_isolate()); }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"is_main_thread()".as_ptr());
                        t.live()
                    }, c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(), 500, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                {
                                    Map::set_instance_type(
                                        custom_map.arrow().arrow().arrow(),
                                        instance_types::NAME_DICTIONARY_TYPE,
                                    );
                                    RootsTable::slot(
                                        Isolate::roots_table(WithIsolateScopeMixinVtable::<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        )),
                                        RootIndex::RegExpMultipleCache,
                                    )
                                    .store(TaggedObject::from_tagged_impl(custom_map.deref().base.base));
                                    let sync = SynchronizationPointSupport::get();
                                    let timeout = TimeDelta { delta: 10000000 };
                                    {
                                        rt::temp!(t, basic_string<i8>);
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            c"MakeThinString".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        SynchronizationPointSupport::request_block_at(sync, t.live(), timeout);
                                    }
                                    rt::scoped!(UniquePtrConsumeCodeCacheTask, task = UniquePtrConsumeCodeCacheTask::with_p(ScriptCompiler::start_consuming_code_cache(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), make_unique_0_cached_data(VectorWasmType::data(&raw mut cache), VectorWasmType::size(&raw const cache) as i32, BufferPolicy::BufferNotOwned))));
                                    rt::check!(
                                        !eq_unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>(
                                            task,
                                            std::ptr::null_mut::<rt::c_void>()
                                        ),
                                        v8_fatal,
                                        c"(task) != nullptr"
                                    );
                                    rt::object!(
                                        thread = TestBodyDeserializeThread::construct(
                                            UniquePtrConsumeCodeCacheTask::new_move(&raw mut task)
                                        )
                                    );
                                    check!(Thread::start(&raw mut (*thread).base.base.base), c"thread.Start()");
                                    check!(
                                        SynchronizationPointSupport::wait_until_blocked(
                                            sync,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"MakeThinString".as_ptr(),
                                                __size: 14,
                                                _of: std::marker::PhantomData
                                            },
                                            timeout
                                        ),
                                        c"sync->WaitUntilBlocked(\"MakeThinString\", kTimeout)"
                                    );
                                    Map::set_instance_type(
                                        custom_map.arrow().arrow().arrow(),
                                        instance_types::JS_MAP_TYPE,
                                    );
                                    check!(
                                        SynchronizationPointSupport::resume(
                                            sync,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"MakeThinString".as_ptr(),
                                                __size: 14,
                                                _of: std::marker::PhantomData
                                            }
                                        ),
                                        c"sync->Resume(\"MakeThinString\")"
                                    );
                                    ParkingThread::parked_join_local_isolate(
                                        thread as *mut ParkingThread,
                                        Isolate::main_thread_local_isolate(WithIsolateScopeMixinVtable::<
                                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                        >::i_isolate(
                                            this as *const WithIsolateScopeMixinVtable<
                                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                            >,
                                        )),
                                    );
                                }
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                        500,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_off_thread_rehash_js_map_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeCacheUntrustedSectionTestOffThreadRehashJSMapTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CodeCacheUntrustedSectionTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"OffThreadRehashJSMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_code_cache_untrusted_section_test(),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                379,
            ),
            SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/sandbox/code-cache-unittest.cc".as_ptr(),
                379,
            ),
            UniquePtrCodeCacheUntrustedSectionTestOffThreadRehashJSMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest>>(TestFactoryImplVtable::<CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest>::new_code_cache_untrusted_section_test_off_thread_rehash_js_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static SYNC_STRING: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"rehash_sync"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyDeserializeThread {
    pub base: ParkingThread,
    pub task: UniquePtrConsumeCodeCacheTask,
}

impl TestBodyDeserializeThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrConsumeCodeCacheTask::destroy_2::<()>(&raw mut (*this).task);
        ParkingThread::destroy(this as *mut ParkingThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut task: UniquePtrConsumeCodeCacheTask) {
        let _task = rt::guard(&raw mut task);
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"DeserializeThread".as_ptr(), 2 * MB),
        );
        *(this as *mut *const rt::Table) = &raw const TEST_BODY_DESERIALIZE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).task = UniquePtrConsumeCodeCacheTask::new_move(&raw mut task);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ConsumeCodeCacheTask::run((*this).task.arrow()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyDeserializeThreadVtable {
    pub destroy: unsafe fn(*mut TestBodyDeserializeThread),
    pub delete: unsafe fn(*mut TestBodyDeserializeThread),
    pub run: unsafe fn(*mut TestBodyDeserializeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TestBodyDeserializeThread),
    pub dispatch: unsafe fn(*mut TestBodyDeserializeThread),
}

impl rt::Destroy for TestBodyDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyDeserializeThread) { TestBodyDeserializeThread::destroy(this) }
}

pub static TEST_BODY_DESERIALIZE_THREAD_VTABLE: rt::Const<(rt::VTable<TestBodyDeserializeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestBodyDeserializeThreadVtable {
            destroy: TestBodyDeserializeThread::destroy,
            delete: |p0| unsafe {
                TestBodyDeserializeThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TestBodyDeserializeThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CodeCacheUntrustedSectionTest::construct(this as *mut CodeCacheUntrustedSectionTest);
        *(this as *mut *const rt::Table) =
            &raw const CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CodeCacheUntrustedSectionTest::destroy(this as *mut CodeCacheUntrustedSectionTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadRehashJSMapTestVtable {
    pub destroy: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest),
    pub delete: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest),
    pub set_up: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest),
    pub tear_down: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest),
    pub test_body: unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest),
    pub setup:
        unsafe fn(*mut CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeCacheUntrustedSectionTestOffThreadRehashJSMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeCacheUntrustedSectionTestOffThreadRehashJSMapTestVtable {
        destroy: CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest::destroy,
        delete: |p0| unsafe {
            CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
