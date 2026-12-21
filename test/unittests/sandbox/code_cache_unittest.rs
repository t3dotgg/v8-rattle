// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/code-cache-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_container;
use crate::include::v8_internal::{GENERIC_FOREIGN_TAG, Internals, MB};
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{Integer, String};
use crate::include::v8_script::{
    BufferPolicy, CachedData, ConsumeCodeCacheTask, NoCacheReason, ScriptCompiler, ScriptCompilerSource,
};
use crate::lib::algorithm::{copy, search};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrCodeCacheTrustedSectionTestInSandboxBaselineCodeTest,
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
    UniquePtrCodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest, allocator, default_delete, eq_unique_ptr,
    make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorU8Vector, vector};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::{check, check_eq, check_ge, v8_fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::vector_of;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{
    AllocationType, CPP_HEAP_POINTER_SLOT_SIZE, MAX_UINT8, POINTER_ALIGNMENT, RELAXED_STORE, TAGGED_SIZE,
};
use crate::src::copies::base::macros::is_aligned_usize_isize;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, handle, indirect_handle_with_isolate};
use crate::src::heap::parked_scope::ParkingThread;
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
    BytecodeValueEncoder, SerializerDeserializer, SerializerDeserializerBytecode,
};
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::snapshot_utils::checksum;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::lib::memory::make_unique_cached_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_code_cache_trusted_section_test, get_type_id_code_cache_untrusted_section_test,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{StaticOneByteResource, TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::assert_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// In official builds we drop the message in CHECK so we cannot check for it in
// these tests.

pub static SOURCE: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"function f() { return 42; }; f();"));

pub unsafe fn set_header_value(data: Ptr<vector<u8, allocator<u8>>>, offset: u32, value: u32) {
    write_little_endian_value(data.data_mut().offset(offset as isize).raw() as usize, value);
}

pub unsafe fn untrusted_section_offset(data: Ptr<vector<u8, allocator<u8>>>) -> u32 {
    SerializedCodeData::HEADER_SIZE.wrapping_add(read_little_endian_value::<u32>(
        data.data().offset(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET as isize).raw() as usize,
    ))
}

/// Updates the payload length and the checksum after changing the payload.
pub unsafe fn update_header(data: Ptr<vector<u8, allocator<u8>>>) {
    let payload = vector_of(data).sub_vector_from(SerializedCodeData::HEADER_SIZE as usize).to_vector();
    set_header_value(data, SerializedData::PAYLOAD_LENGTH_OFFSET, payload.size() as u32);
    set_header_value(data, SerializedCodeData::CHECKSUM_OFFSET, checksum(payload));
}

/// Returns a BytecodeWrapper that refers to the trusted export at |index|, as
/// the serializer encodes it.
pub unsafe fn bytecode_wrapper_with_export(ret: Ptr<vector<u8, allocator<u8>>>, index: u32) {
    rt::scoped!(SnapshotByteSink, object = SnapshotByteSink::new());
    object.put(
        BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(SnapshotSpace::Old),
        Ptr::new(rt::EMPTY.as_ptr()),
    );
    object.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
    object.put_uint30(RootIndex::BytecodeWrapperMap as u32, Ptr::new(rt::EMPTY.as_ptr()));
    object.put(SerializerDeserializer::TRUSTED_POINTER_PREFIX, Ptr::new(rt::EMPTY.as_ptr()));
    object.put(SerializerDeserializer::TRUSTED_EXPORT_REF, Ptr::new(rt::EMPTY.as_ptr()));
    object.put_uint30(index, Ptr::new(rt::EMPTY.as_ptr()));
    *ret.m() = vector::new_copy(object.data());
}

/// Corrupted in-sandbox objects must not make the code serializer put arbitrary
/// trusted objects or external pointers into the trusted section.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTest {
    pub base: TestWithContext,
    pub sfi: Handle_2<SharedFunctionInfo>,
    pub name: Handle_2<HeapObject>,
}

rt::derives!(CodeCacheTrustedSectionTest, base: TestWithContext);

impl CodeCacheTrustedSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_CACHE_TRUSTED_SECTION_TEST_VTABLE));
        self.m().sfi = Handle_2::<SharedFunctionInfo>::new();
        self.m().name = Handle_2::<HeapObject>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    /// Compiles kSource. The script name is an in-sandbox object that the code
    /// serializer visits.
    #[inline]
    pub unsafe fn compile(&self) {
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(
                    self,
                    rt::scoped(string::with_n(256, b'n' as i8, rt::zeroed!(allocator<i8>))).0.c_str()
                )),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, SOURCE.p().cast()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        self.m().sfi = indirect_handle_with_isolate(
            Utils::open_direct_handle_unbound_script(
                Ptr::to(&mut ScriptCompiler::compile_unbound_script(
                    TestWithIsolate::isolate(self),
                    source.p(),
                    ScriptCompiler::NO_COMPILE_OPTIONS,
                    NoCacheReason::NoCacheNoReason,
                ))
                .to_local_checked()
                .deref(),
            ),
            TestWithIsolate::i_isolate(self),
        );
        self.m().name = handle::<_, Handle_2<HeapObject>>(
            cast::<HeapObject, Object, _, TaggedHeapObject>(
                cast::<Script, HeapObject, _, Tagged<Script>>(self.sfi.script()).name(),
            ),
            TestWithIsolate::i_isolate(self),
        );
    }

    #[inline]
    pub unsafe fn serialize(&self) -> Ptr<CachedData> {
        CodeSerializer::serialize(TestWithIsolate::i_isolate(self), self.sfi)
    }

    /// Serializes with the script name disguised as an object with |map|.
    #[inline]
    pub unsafe fn serialize_with_name_map(&self, map: Tagged<Map>) -> Ptr<CachedData> {
        self.name.set_map_word(map, RELAXED_STORE);
        self.serialize()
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
        type_info: ptr::null(),
        slots: CodeCacheTrustedSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxBaselineCodeTest {
    pub base: CodeCacheTrustedSectionTest,
}

rt::derives!(CodeCacheTrustedSectionTestInSandboxBaselineCodeTest, base: CodeCacheTrustedSectionTest);

impl CodeCacheTrustedSectionTestInSandboxBaselineCodeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        self.compile();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"OutsideSandbox".p()));
                    !DeathTest::create(c"{ name_->WriteField<uint32_t>( Code::kFlagsOffset, Code::KindField::encode(CodeKind::BASELINE)); SerializeWithNameMap(ReadOnlyRoots(i_isolate()).code_map()); }".p(), t, c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 133, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.name.write_field(
                                    Code::FLAGS_OFFSET as usize,
                                    <BitField<CodeKind, 0, 4>>::encode(CodeKind::BASELINE),
                                );
                                self.serialize_with_name_map(Tagged::from_tagged_read_only(
                                    ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).code_map(),
                                ));
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".p(),
                            133,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheTrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InSandboxBaselineCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 125)).0), get_type_id_code_cache_trusted_section_test(), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 125), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 125), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheTrustedSectionTestInSandboxBaselineCodeTest>(TestFactoryImpl::<CodeCacheTrustedSectionTestInSandboxBaselineCodeTest>::new_code_cache_trusted_section_test_in_sandbox_baseline_code_test())).0).release().cast())
    };
}

impl CodeCacheTrustedSectionTestInSandboxBaselineCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheTrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BASELINE_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheTrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxBaselineCodeTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest {
    pub base: CodeCacheTrustedSectionTest,
}

rt::derives!(CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest, base: CodeCacheTrustedSectionTest);

impl CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        self.compile();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"OutsideSandbox".p()));
                    !DeathTest::create(c"{ name_->WriteField<uint32_t>(Code::kFlagsOffset, Code::KindField::encode(CodeKind::BUILTIN)); SerializeWithNameMap(ReadOnlyRoots(i_isolate()).code_map()); }".p(), t, c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 144, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                self.name.write_field(
                                    Code::FLAGS_OFFSET as usize,
                                    <BitField<CodeKind, 0, 4>>::encode(CodeKind::BUILTIN),
                                );
                                self.serialize_with_name_map(Tagged::from_tagged_read_only(
                                    ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).code_map(),
                                ));
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".p(),
                            144,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_in_sandbox_builtin_code_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheTrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InSandboxBuiltinCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 136)).0), get_type_id_code_cache_trusted_section_test(), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 136), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheTrustedSectionTestInSandboxBuiltinCodeTest>(TestFactoryImpl::<CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest>::new_code_cache_trusted_section_test_in_sandbox_builtin_code_test())).0).release().cast())
    };
}

impl CodeCacheTrustedSectionTestInSandboxBuiltinCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheTrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_BUILTIN_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheTrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxBuiltinCodeTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxInterpreterDataTest {
    pub base: CodeCacheTrustedSectionTest,
}

rt::derives!(CodeCacheTrustedSectionTestInSandboxInterpreterDataTest, base: CodeCacheTrustedSectionTest);

impl CodeCacheTrustedSectionTestInSandboxInterpreterDataTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(flag_scope = FlagScope::<bool>::construct(V8_FLAGS.p().interpreted_frames_native_stack.p(), true));
        self.compile();
        assert_death_if_supported!(
            self.serialize_with_name_map(Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).interpreter_data_map()
            )),
            c"OutsideSandbox".p(),
            jump,
            c"SerializeWithNameMap(ReadOnlyRoots(i_isolate()).interpreter_data_map())",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            152
        );
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_in_sandbox_interpreter_data_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheTrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InSandboxInterpreterData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_code_cache_trusted_section_test(), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 147), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheTrustedSectionTestInSandboxInterpreterDataTest>(TestFactoryImpl::<CodeCacheTrustedSectionTestInSandboxInterpreterDataTest>::new_code_cache_trusted_section_test_in_sandbox_interpreter_data_test())).0).release().cast())
    };
}

impl CodeCacheTrustedSectionTestInSandboxInterpreterDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheTrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_INTERPRETER_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheTrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxInterpreterDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest {
    pub base: CodeCacheTrustedSectionTest,
}

rt::derives!(CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest, base: CodeCacheTrustedSectionTest);

impl CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        self.compile();
        assert_death_if_supported!(
            self.serialize_with_name_map(Tagged::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(TestWithIsolate::i_isolate(self)).bytecode_array_map()
            )),
            c"OutsideSandbox".p(),
            jump,
            c"SerializeWithNameMap(ReadOnlyRoots(i_isolate()).bytecode_array_map())",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            159
        );
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_in_sandbox_exposed_trusted_object_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheTrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InSandboxExposedTrustedObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_code_cache_trusted_section_test(), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 155), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest>(TestFactoryImpl::<CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest>::new_code_cache_trusted_section_test_in_sandbox_exposed_trusted_object_test())).0).release().cast())
    };
}

impl CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheTrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_TRUSTED_SECTION_TEST_IN_SANDBOX_EXPOSED_TRUSTED_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheTrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheTrustedSectionTestInSandboxExposedTrustedObjectTestVtable {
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

/// The address of the Foreign is a known external reference, but its tag must
/// not be in a code cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest {
    pub base: CodeCacheTrustedSectionTest,
}

rt::derives!(CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest, base: CodeCacheTrustedSectionTest);

impl CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        self.compile();
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"kSerializableExternalPointerTags".p()));
                    !DeathTest::create(c"{ Cast<Script>(sfi_->script()) ->set_name(*i_isolate()->factory()->NewForeign<kGenericForeignTag>( ExternalReference::isolate_address(i_isolate()).address())); Serialize(); }".p(), t, c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 173, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                cast::<Script, HeapObject, _, Tagged<Script>>(self.sfi.script()).set_name(
                                    TaggedObject::from_tagged_impl(
                                        TestWithIsolate::i_isolate(self)
                                            .factory()
                                            .new_foreign::<{ GENERIC_FOREIGN_TAG }>(
                                                ExternalReference::isolate_address_with_isolate(
                                                    TestWithIsolate::i_isolate(self),
                                                )
                                                .address(),
                                                AllocationType::Young,
                                            )
                                            .deref()
                                            .base
                                            .base,
                                    ),
                                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                                );
                                self.serialize();
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".p(),
                            173,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_trusted_section_test_non_serializable_external_pointer_tag_test_test_info() {
    *CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheTrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonSerializableExternalPointerTag".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_code_cache_trusted_section_test(), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 164), SuiteApiResolver::<CodeCacheTrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest>(TestFactoryImpl::<CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest>::new_code_cache_trusted_section_test_non_serializable_external_pointer_tag_test())).0).release().cast())
    };
}

impl CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheTrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_TRUSTED_SECTION_TEST_NON_SERIALIZABLE_EXTERNAL_POINTER_TAG_TEST_VTABLE));
        // The address of the Foreign is a known external reference, but its tag must
        // not be in a code cache.
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheTrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheTrustedSectionTestNonSerializableExternalPointerTagTestVtable {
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

/// Out-of-bounds indices into the deserializer's vectors are caught by the
/// libc++ hardening, which crashes without a message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTest {
    pub base: TestWithContext,
}

rt::derives!(CodeCacheUntrustedSectionTest, base: TestWithContext);

impl CodeCacheUntrustedSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn produce_code_cache(&self, ret: Ptr<vector<u8, allocator<u8>>>) {
        TestWithIsolate::i_isolate(self).compilation_cache().disable_script_and_eval();
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, SOURCE.p().cast()),
                Ptr::null(),
                Ptr::null()
            )
        );
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cache = unique_ptr::<CachedData, default_delete<CachedData>>::with_ptr(ScriptCompiler::create_code_cache(Ptr::to(&mut ScriptCompiler::compile_unbound_script(TestWithIsolate::isolate(self), source.p(), ScriptCompiler::NO_COMPILE_OPTIONS, NoCacheReason::NoCacheNoReason)).to_local_checked())));
        *ret.m() = vector::with_first_first(cache.data, cache.data.offset(cache.length as isize));
    }

    /// Returns a code cache for kSource whose untrusted section is replaced by
    /// |root|.
    #[inline]
    pub unsafe fn make_code_cache(&self, ret: Ptr<vector<u8, allocator<u8>>>, root: Ptr<SnapshotByteSink>) {
        self.produce_code_cache(ret);
        let _data = rt::guard(ret);
        ret.resize(untrusted_section_offset(ret) as usize);
        ret.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(ret.end_mut()),
            root.data().begin(),
            root.data().end(),
        );
        // End of the root's deferred objects and of the untrusted section.
        ret.insert_str_usize(
            __wrap_iter::from_ptr(ret.end_mut()),
            2,
            Ptr::to(&mut SerializerDeserializer::SYNCHRONIZE),
        );
        // Padding as added by Serializer::pad.
        ret.insert_str_usize(__wrap_iter::from_ptr(ret.end_mut()), 3, Ptr::to(&mut SerializerDeserializer::NOP));
        while !is_aligned_usize_isize(ret.size(), POINTER_ALIGNMENT) {
            ret.push_back_move(SerializerDeserializer::NOP);
        }
        update_header(ret);
        core::mem::forget(_data);
    }

    #[inline]
    pub unsafe fn consume(&self, data: Ptr<vector<u8, allocator<u8>>>) {
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::new(
                TestWithIsolate::new_string(self, SOURCE.p().cast()),
                {
                    let p = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
                    p.construct(data.data(), data.size() as i32, BufferPolicy::BufferNotOwned);
                    p
                },
                Ptr::null()
            )
        );
        use_!(Use::new(Ptr::to(&mut ScriptCompiler::compile_unbound_script(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason
        ))));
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
        type_info: ptr::null(),
        slots: CodeCacheUntrustedSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(RootsTable::ENTRIES_COUNT as u32, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(untrusted.p()));
        assert_death_if_supported!(
            self.consume(cache.p()),
            c"kEntriesCount".p(),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            222
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_root_index_out_of_bounds_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"RootIndexOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 216)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 216), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 216), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest>::new_code_cache_untrusted_section_test_root_index_out_of_bounds_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_ROOT_INDEX_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestRootIndexOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // kSource has no external references.
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        untrusted.put(SerializerDeserializer::TRUSTED_EXTERNAL_REF, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(0, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(untrusted.p()));
        assert_death_if_supported!(
            self.consume(cache.p()),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            231
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_external_reference_index_out_of_bounds_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExternalReferenceIndexOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 225)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 225), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 225), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest>::new_code_cache_untrusted_section_test_external_reference_index_out_of_bounds_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_EXTERNAL_REFERENCE_INDEX_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestExternalReferenceIndexOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        untrusted.put(SerializerDeserializer::OFF_HEAP_BACKING_STORE, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint32(1024, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(untrusted.p()));
        assert_death_if_supported!(
            self.consume(cache.p()),
            c"byte_length".p(),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            240
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_backing_store_longer_than_section_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackingStoreLongerThanSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 234), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest>::new_code_cache_untrusted_section_test_backing_store_longer_than_section_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_BACKING_STORE_LONGER_THAN_SECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestBackingStoreLongerThanSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.produce_code_cache());
        // The wrapper of the top-level bytecode, which is export 0.
        rt::object!(vector<u8, allocator<u8>>, wrapper = bytecode_wrapper_with_export(0));
        let it = search(
            cache.begin_mut().add(untrusted_section_offset(cache.p()) as isize),
            cache.end_mut(),
            wrapper.begin_mut(),
            wrapper.end_mut(),
        );
        check!(!eq_wrap_iter(it, cache.end_mut()), c"it != cache.end()");
        // Out of bounds, and encoded in one byte like 0.
        rt::object!(vector<u8, allocator<u8>>, out_of_bounds = bytecode_wrapper_with_export(63));
        check_eq!(out_of_bounds.size(), wrapper.size(), c"out_of_bounds.size() == wrapper.size()");
        copy(out_of_bounds.begin_mut(), out_of_bounds.end_mut(), it);
        update_header(cache.p());
        assert_death_if_supported!(
            self.consume(cache.p()),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            255
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_trusted_export_index_out_of_bounds_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrustedExportIndexOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 243), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest>::new_code_cache_untrusted_section_test_trusted_export_index_out_of_bounds_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_EXPORT_INDEX_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestTrustedExportIndexOutOfBoundsTestVtable {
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

/// Untrusted references are only valid in the trusted section, so there are no
/// objects to refer to yet.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        untrusted.put(SerializerDeserializer::UNTRUSTED_REF, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(0, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(untrusted.p()));
        assert_death_if_supported!(
            self.consume(cache.p()),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            265
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_untrusted_ref_in_untrusted_section_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"UntrustedRefInUntrustedSection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 260)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 260), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 260), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest>::new_code_cache_untrusted_section_test_untrusted_ref_in_untrusted_section_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_UNTRUSTED_REF_IN_UNTRUSTED_SECTION_TEST_VTABLE));
        // Untrusted references are only valid in the trusted section, so there are no
        // objects to refer to yet.
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestUntrustedRefInUntrustedSectionTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestDisallowedSpacesTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestDisallowedSpacesTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestDisallowedSpacesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(VectorU8Vector, caches = VectorU8Vector::new());
        {
            let mut t = rt::room!([SnapshotSpace; 2]);
            *t.p().cast::<SnapshotSpace>().m() = SnapshotSpace::Trusted;
            *t.p().cast::<SnapshotSpace>().add(1).m() = SnapshotSpace::Code;
            let range = initializer_list::<SnapshotSpace>::of(t.p().raw());
            for space in rt::values(range.begin(), range.end()) {
                rt::scoped!(SnapshotByteSink, object = SnapshotByteSink::new());
                object.put(
                    BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(space),
                    Ptr::new(rt::EMPTY.as_ptr()),
                );
                object.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
                object.put_uint30(RootIndex::FixedArrayMap as u32, Ptr::new(rt::EMPTY.as_ptr()));
                object.put_uint30(2, Ptr::new(rt::EMPTY.as_ptr()));
                rt::object!(vector<u8, allocator<u8>>, t_2 = self.make_code_cache(object.p()));
                caches.push_back(t_2);
            }
        }
        // Allocated in read-only space.
        rt::scoped!(SnapshotByteSink, meta_map = SnapshotByteSink::new());
        meta_map.put(SerializerDeserializer::NEW_CONTEXTLESS_META_MAP, Ptr::new(rt::EMPTY.as_ptr()));
        meta_map.put_uint30(instance_types::MAP_TYPE as u32, Ptr::new(rt::EMPTY.as_ptr()));
        {
            rt::object!(vector<u8, allocator<u8>>, t = self.make_code_cache(meta_map.p()));
            caches.push_back(t);
        }
        for cache in rt::each(caches.begin_mut().__i, caches.end_mut().__i) {
            assert_death_if_supported!(
                self.consume(cache),
                c"AllocationType::kOld".p(),
                jump,
                c"Consume(cache)",
                c"../../test/unittests/sandbox/code-cache-unittest.cc",
                285
            );
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_disallowed_spaces_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"DisallowedSpaces".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 268), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestDisallowedSpacesTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestDisallowedSpacesTest>::new_code_cache_untrusted_section_test_disallowed_spaces_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestDisallowedSpacesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_DISALLOWED_SPACES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestDisallowedSpacesTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestTrustedBytecodesTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestTrustedBytecodesTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestTrustedBytecodesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let mut i: i32 = 0;
        while i <= MAX_UINT8 {
            'next: {
                let bytecode = i as SerializerDeserializerBytecode;
                if !SerializerDeserializer::is_trusted_bytecode(bytecode) {
                    break 'next;
                }
                rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
                untrusted.put(bytecode, Ptr::new(rt::EMPTY.as_ptr()));
                rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(untrusted.p()));
                assert_death_if_supported!(
                    self.consume(cache.p()),
                    c"InTrustedSection".p(),
                    jump,
                    c"Consume(cache)",
                    c"../../test/unittests/sandbox/code-cache-unittest.cc",
                    297
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_trusted_bytecodes_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"TrustedBytecodes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 289), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestTrustedBytecodesTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestTrustedBytecodesTest>::new_code_cache_untrusted_section_test_trusted_bytecodes_test())).0).release().cast())
    };
}

impl CodeCacheUntrustedSectionTestTrustedBytecodesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_TRUSTED_BYTECODES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestTrustedBytecodesTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadExternalStringTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestOffThreadExternalStringTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestOffThreadExternalStringTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(
            stress_background_compile = FlagScope::<bool>::construct(V8_FLAGS.p().stress_background_compile.p(), true)
        );
        let live_external = Ptr::to(&mut String::new_external_one_byte(
            TestWithIsolate::isolate(self),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()).cast::<StaticOneByteResource>(),
                StaticOneByteResource::new(EXTERNAL_DATA.p().cast()),
            )
            .cast(),
        ))
        .to_local_checked();
        let resource_handle = Utils::open_direct_handle_string(live_external.deref())
            .read_field::<u32>(Internals::STRING_RESOURCE_OFFSET as usize);
        let payload_slots = (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32;
        const { assert!(size_of::<ExternalOneByteString>() % TAGGED_SIZE as usize == 0) };
        const { assert!(CPP_HEAP_POINTER_SLOT_SIZE == TAGGED_SIZE) };
        const { assert!(Internals::STRING_RESOURCE_OFFSET >= TAGGED_SIZE) };
        const { assert!(Internals::STRING_RESOURCE_OFFSET % TAGGED_SIZE == 0) };
        let mut payload: [u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize] =
            [0; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize];
        payload
            [(offset_of!(crate::src::objects::string::String, length) - TAGGED_SIZE as usize) / TAGGED_SIZE as usize] =
            (rt::len(EXTERNAL_DATA.p()) - 1) as u32;
        payload[((Internals::STRING_RESOURCE_OFFSET - TAGGED_SIZE) / TAGGED_SIZE) as usize] = resource_handle;
        rt::scoped!(SnapshotByteSink, extra_object = SnapshotByteSink::new());
        extra_object.put(
            BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(
                SnapshotSpace::Old,
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        extra_object.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put_uint30(RootIndex::ExternalOneByteStringMap as u32, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put(SerializerDeserializer::VARIABLE_RAW_DATA, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put_uint30(payload_slots, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put_raw(
            payload.p().cast(),
            size_of::<[u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize]>(),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(extra_object.p()));
        assert_death_if_supported!(
            self.consume(cache.p()),
            c"is_main_thread()".p(),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            340
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_off_thread_external_string_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadExternalString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 301)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 301), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestOffThreadExternalStringTest>::new_code_cache_untrusted_section_test_off_thread_external_string_test())).0).release().cast())
    };
}

pub static EXTERNAL_DATA: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"hello"));

impl CodeCacheUntrustedSectionTestOffThreadExternalStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestOffThreadExternalStringTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(
            stress_background_compile = FlagScope::<bool>::construct(V8_FLAGS.p().stress_background_compile.p(), true)
        );
        TestWithIsolate::i_isolate(self)
            .factory()
            .internalize_utf8_string(string_view::from_value(TEST_BODY_EXTERNAL_DATA.p().cast()));
        let live_external = Ptr::to(&mut String::new_external_one_byte(
            TestWithIsolate::isolate(self),
            rt::new_at(
                rt::operator_new(size_of::<StaticOneByteResource>()).cast::<StaticOneByteResource>(),
                StaticOneByteResource::new(TEST_BODY_EXTERNAL_DATA.p().cast()),
            )
            .cast(),
        ))
        .to_local_checked();
        let raw_live = Utils::open_direct_handle_string(live_external.deref());
        let payload_slots = (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32;
        let mut payload: [u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize] =
            [0; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize];
        rt::memcpy_inline(
            payload.p().cast::<rt::c_void>(),
            Ptr::new(HeapObject::address(&raw_live).wrapping_add(TAGGED_SIZE as usize) as *mut rt::c_void),
            size_of::<[u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize]>(),
        );
        rt::scoped!(SnapshotByteSink, extra_object = SnapshotByteSink::new());
        extra_object.put(
            BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(
                SnapshotSpace::Old,
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        extra_object.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put_uint30(RootIndex::ExternalInternalizedOneByteStringMap as u32, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put(SerializerDeserializer::VARIABLE_RAW_DATA, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put_uint30(payload_slots, Ptr::new(rt::EMPTY.as_ptr()));
        extra_object.put_raw(
            payload.p().cast(),
            size_of::<[u32; (size_of::<ExternalOneByteString>() / TAGGED_SIZE as usize - 1) as u32 as usize]>(),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.make_code_cache(extra_object.p()));
        assert_death_if_supported!(
            self.consume(cache.p()),
            c"is_main_thread()".p(),
            jump,
            c"Consume(cache)",
            c"../../test/unittests/sandbox/code-cache-unittest.cc",
            376
        );
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_off_thread_external_string_make_thin_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadExternalStringMakeThin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 343)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 343), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 343), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest>::new_code_cache_untrusted_section_test_off_thread_external_string_make_thin_test())).0).release().cast())
    };
}

pub static TEST_BODY_EXTERNAL_DATA: rt::Const<[i8; 6]> = rt::Const::new(rt::chars(b"hello"));

impl CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_EXTERNAL_STRING_MAKE_THIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestOffThreadExternalStringMakeThinTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest {
    pub base: CodeCacheUntrustedSectionTest,
}

rt::derives!(CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest, base: CodeCacheUntrustedSectionTest);

impl CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::object!(
            concurrent_cache_deserialization =
                FlagScope::<bool>::construct(V8_FLAGS.p().concurrent_cache_deserialization.p(), true)
        );
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let donor = v8_container::Map::make(TestWithIsolate::isolate(self));
        check!(Ptr::to(&mut donor.as_().create_data_property(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"rehash_test_prop".p())), Local::from_local_integer(Integer::make(TestWithIsolate::isolate(self), 1)))).from_just_move(), c"donor.As<v8::Object>() ->CreateDataProperty(context(), NewString(\"rehash_test_prop\"), v8::Integer::New(isolate(), 1)) .FromJust()");
        let custom_map = <DirectHandle<Map>>::with_object(
            cast::<HeapObject, JSMap, _, TaggedHeapObject>(Utils::open_direct_handle_map(donor.deref()).deref()).map(),
            TestWithIsolate::i_isolate(self),
        );
        check_eq!(
            custom_map.instance_type(),
            instance_types::JS_MAP_TYPE,
            c"custom_map->instance_type() == JS_MAP_TYPE"
        );
        const { assert!(size_of::<JSMap>() == (4 * TAGGED_SIZE) as usize) };
        let size_in_tagged = custom_map.instance_size_in_words();
        check_ge!(size_in_tagged, 4, c"size_in_tagged >= 4");
        let sync_string = <DirectHandle<crate::src::objects::string::String>>::from_handle(
            TestWithIsolate::i_isolate(self)
                .factory()
                .internalize_utf8_string(string_view::from_value(SYNC_STRING.p().cast())),
        );
        check!(is_seq_one_byte_string_heap_object(sync_string.deref().base), c"IsSeqOneByteString(*sync_string)");
        let string_size_in_tagged: u32 = 6;
        let string_payload_slots: u32 = 5;
        rt::scoped!(SnapshotByteSink, untrusted = SnapshotByteSink::new());
        // Deserialized while custom_map has NAME_DICTIONARY_TYPE so it is queued for
        // rehashing, then custom_map is flipped back to JS_MAP_TYPE at the sync
        // point before OffThreadObjectDeserializer::Deserialize calls Rehash().
        untrusted.put(
            BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(
                SnapshotSpace::Old,
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(RootIndex::RegExpMultipleCache as u32, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(RootIndex::EmptyFixedArray as u32, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(RootIndex::EmptyFixedArray as u32, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(RootIndex::EmptyOrderedHashMap as u32, Ptr::new(rt::EMPTY.as_ptr()));
        for _ in 4..size_in_tagged {
            untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
            untrusted.put_uint30(RootIndex::UndefinedValue as u32, Ptr::new(rt::EMPTY.as_ptr()));
        }
        untrusted.put(SerializerDeserializer::SYNCHRONIZE, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put(
            BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(
                SnapshotSpace::Old,
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        untrusted.put(SerializerDeserializer::ROOT_ARRAY, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(RootIndex::InternalizedOneByteStringMap as u32, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(string_size_in_tagged, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put(SerializerDeserializer::VARIABLE_RAW_DATA, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_uint30(string_payload_slots, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put_raw(
            Ptr::new(HeapObject::address(&sync_string).wrapping_add(TAGGED_SIZE as usize) as *mut u8),
            (string_payload_slots * TAGGED_SIZE as u32) as usize,
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        untrusted.put(SerializerDeserializer::SYNCHRONIZE, Ptr::new(rt::EMPTY.as_ptr()));
        untrusted.put(SerializerDeserializer::SYNCHRONIZE, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(vector<u8, allocator<u8>>, mut cache = self.produce_code_cache());
        cache.resize(SerializedCodeData::HEADER_SIZE as usize);
        rt::scoped!(SnapshotByteSink, trusted = SnapshotByteSink::new());
        trusted.put_uint30(0, Ptr::new(rt::EMPTY.as_ptr()));
        trusted.put(SerializerDeserializer::SYNCHRONIZE, Ptr::new(rt::EMPTY.as_ptr()));
        while !is_aligned_usize_isize(trusted.data().size(), POINTER_ALIGNMENT) {
            trusted.put(SerializerDeserializer::NOP, Ptr::new(rt::EMPTY.as_ptr()));
        }
        cache.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(cache.end_mut()),
            trusted.data().begin(),
            trusted.data().end(),
        );
        set_header_value(cache.p(), SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET, trusted.data().size() as u32);
        cache.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(cache.end_mut()),
            untrusted.data().begin(),
            untrusted.data().end(),
        );
        cache.insert_str_usize(__wrap_iter::from_ptr(cache.end_mut()), 3, Ptr::to(&mut SerializerDeserializer::NOP));
        while !is_aligned_usize_isize(cache.size(), POINTER_ALIGNMENT) {
            cache.push_back_move(SerializerDeserializer::NOP);
        }
        update_header(cache.p());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"is_main_thread()".p()));
                    !DeathTest::create(c"{ custom_map->set_instance_type(NAME_DICTIONARY_TYPE); i_isolate() ->roots_table() .slot(RootIndex::kRegExpMultipleCache) .store(*custom_map); auto* sync = base::SynchronizationPointSupport::Get(); constexpr auto kTimeout = base::TimeDelta::FromSeconds(10); sync->RequestBlockAt(\"MakeThinString\", kTimeout); std::unique_ptr<v8::ScriptCompiler::ConsumeCodeCacheTask> task( v8::ScriptCompiler::StartConsumingCodeCache( isolate(), std::make_unique<v8::ScriptCompiler::CachedData>( cache.data(), static_cast<int>(cache.size()), v8::ScriptCompiler::CachedData::BufferNotOwned))); do { if ((__builtin_expect(!!(!((task) != nullptr)), 0))) { V8_Fatal(\"Check failed: %s.\", \"(task) != nullptr\"); } } while (false); DeserializeThread thread(std::move(task)); do { if ((__builtin_expect(!!(!(thread.Start())), 0))) { V8_Fatal(\"Check failed: %s.\", \"thread.Start()\"); } } while (false); do { if ((__builtin_expect(!!(!(sync->WaitUntilBlocked(\"MakeThinString\", kTimeout))), 0))) { V8_Fatal(\"Check failed: %s.\", \"sync->WaitUntilBlocked(\\\"MakeThinString\\\", kTimeout)\"); } } while (false); custom_map->set_instance_type(JS_MAP_TYPE); do { if ((__builtin_expect(!!(!(sync->Resume(\"MakeThinString\"))), 0))) { V8_Fatal(\"Check failed: %s.\", \"sync->Resume(\\\"MakeThinString\\\")\"); } } while (false); thread.ParkedJoin(i_isolate()->main_thread_local_isolate()); }".p(), t, c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 500, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                custom_map.set_instance_type(instance_types::NAME_DICTIONARY_TYPE);
                                TestWithIsolate::i_isolate(self)
                                    .roots_table()
                                    .slot(RootIndex::RegExpMultipleCache)
                                    .store(TaggedObject::from_tagged_impl(custom_map.deref().base.base));
                                let sync = SynchronizationPointSupport::get();
                                let timeout = TimeDelta { delta: 10000000 };
                                sync.request_block_at(
                                    Ptr::to(
                                        &mut rt::scoped(string::with_value(
                                            c"MakeThinString".p(),
                                            rt::zeroed!(allocator<i8>),
                                        ))
                                        .0,
                                    ),
                                    timeout,
                                );
                                rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_ptr(ScriptCompiler::start_consuming_code_cache(TestWithIsolate::isolate(self), make_unique_cached_data(cache.data_mut(), cache.size() as i32, BufferPolicy::BufferNotOwned))));
                                rt::check!(!eq_unique_ptr(task, Ptr::null()), v8_fatal, c"(task) != nullptr");
                                rt::object!(
                                    thread = TestBodyDeserializeThread::construct(unique_ptr::new_move(task.p()))
                                );
                                check!(thread.start(), c"thread.Start()");
                                check!(
                                    sync.wait_until_blocked(string_view::of(c"MakeThinString"), timeout),
                                    c"sync->WaitUntilBlocked(\"MakeThinString\", kTimeout)"
                                );
                                custom_map.set_instance_type(instance_types::JS_MAP_TYPE);
                                check!(
                                    sync.resume(string_view::of(c"MakeThinString")),
                                    c"sync->Resume(\"MakeThinString\")"
                                );
                                thread.parked_join_local_isolate(
                                    TestWithIsolate::i_isolate(self).main_thread_local_isolate(),
                                );
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/sandbox/code-cache-unittest.cc".p(),
                            500,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_cache_untrusted_section_test_off_thread_rehash_js_map_test_test_info() {
    *CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeCacheUntrustedSectionTest".p(), rt::zeroed!(allocator<i8>))).0), c"OffThreadRehashJSMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 379)).0), get_type_id_code_cache_untrusted_section_test(), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_set_up_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 379), SuiteApiResolver::<CodeCacheUntrustedSectionTest>::get_tear_down_case_or_suite(c"../../test/unittests/sandbox/code-cache-unittest.cc".p(), 379), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeCacheUntrustedSectionTestOffThreadRehashJSMapTest>(TestFactoryImpl::<CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest>::new_code_cache_untrusted_section_test_off_thread_rehash_js_map_test())).0).release().cast())
    };
}

pub static SYNC_STRING: rt::Const<[i8; 12]> = rt::Const::new(rt::chars(b"rehash_sync"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyDeserializeThread {
    pub base: ParkingThread,
    pub task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
}

rt::derives!(TestBodyDeserializeThread, base: ParkingThread);

impl TestBodyDeserializeThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.task.destroy::<(), (), (), ()>();
        ParkingThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, mut task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>) {
        let _task = rt::guard(task.p());
        ParkingThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"DeserializeThread".p(), 2 * MB)));
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TEST_BODY_DESERIALIZE_THREAD_VTABLE));
        self.m().task = unique_ptr::new_move(task.p());
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.run(); }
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
    unsafe fn destroy(this: *mut TestBodyDeserializeThread) { TestBodyDeserializeThread::destroy(&*this) }
}

pub static TEST_BODY_DESERIALIZE_THREAD_VTABLE: rt::Const<(rt::VTable<TestBodyDeserializeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestBodyDeserializeThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

impl CodeCacheUntrustedSectionTestOffThreadRehashJSMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CodeCacheUntrustedSectionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_CACHE_UNTRUSTED_SECTION_TEST_OFF_THREAD_REHASH_JS_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeCacheUntrustedSectionTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: CodeCacheUntrustedSectionTestOffThreadRehashJSMapTestVtable {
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
