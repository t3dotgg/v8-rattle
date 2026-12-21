// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-factory-unittest.cc

use std::ptr;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::ScriptType;
use crate::lib::memory::{
    UniquePtrLocalFactoryTestAstConsStringCreatesConsStringTest,
    UniquePtrLocalFactoryTestAstRawStringIsInternalizedTest, UniquePtrLocalFactoryTestEagerFunctionTest,
    UniquePtrLocalFactoryTestEmptyScriptTest, UniquePtrLocalFactoryTestGCDuringPublishTest,
    UniquePtrLocalFactoryTestImplicitNameFunctionTest, UniquePtrLocalFactoryTestLazyFunctionTest,
    UniquePtrLocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest,
    UniquePtrLocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::DeclarationScope;
use crate::src::base::vector::{Vector, static_one_byte_vector, vector_of_with_size};
use crate::src::common::globals::{
    AllocationType, FUNCTION_LITERAL_ID_TOP_LEVEL, NativesFlag, RELAXED_LOAD, REPLMode, construct_language_mode,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::heap_object::{is_cons_string, is_internalized_string_heap_object};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_local_factory_test;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_ne_4, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn decode_utf8(ret: Ptr<vector<u16, allocator<u16>>>, string: Ptr<string>) {
    if string.empty() {
        *ret.m() = vector::new();
        return;
    }
    let utf8_data = Vector::<u8>::cast(vector_of_with_size(string.data(), string.length()));
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    *ret.m() = vector::<u16, allocator<u16>>::with_n(decoder.utf16_length() as usize);
    let _utf16 = rt::guard(ret);
    decoder.decode_u16::<{ Utf8DfaDecoder::ACCEPT }, Utf8DfaDecoder, { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES }>(ret.index_mut(0), utf8_data);
    core::mem::forget(_utf16);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest {
    pub base: TestWithIsolateAndZone,
    pub save_flags: SaveFlags,
    pub state: UnoptimizedCompileState,
    pub reusable_state: ReusableUnoptimizedCompileState,
    pub parse_info: ParseInfo,
    pub local_isolate: Ptr<LocalIsolate>,
    pub source_string: Handle_2<String>,
    pub script: Handle_2<Script>,
}

rt::derives!(LocalFactoryTest, base: TestWithIsolateAndZone);

impl LocalFactoryTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_FACTORY_TEST_VTABLE));
        self.parse_info.destroy();
        self.reusable_state.destroy();
        self.state.destroy();
        self.save_flags.destroy();
        TestWithIsolateAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_FACTORY_TEST_VTABLE));
        self.save_flags.construct();
        self.m().state = UnoptimizedCompileState::new();
        self.reusable_state.construct(InternalTestWithIsolate::isolate(self));
        self.parse_info.construct(
            InternalTestWithIsolate::isolate(self),
            UnoptimizedCompileFlags::for_toplevel_compile(
                InternalTestWithIsolate::isolate(self),
                true,
                construct_language_mode(V8_FLAGS.use_strict.to_value()),
                REPLMode::No,
                ScriptType::Classic,
                V8_FLAGS.lazy.to_value(),
            ),
            self.state.p(),
            self.reusable_state.p(),
        );
        self.m().local_isolate = InternalTestWithIsolate::isolate(self).main_thread_local_isolate();
        self.m().source_string = Handle_2::<String>::new();
        self.m().script = Handle_2::<Script>::new();
    }

    #[inline]
    pub unsafe fn parse_program(&self, source: Ptr<i8>) -> Ptr<FunctionLiteral> {
        rt::object!(vector<u16, allocator<u16>>, utf16_source = decode_utf8(Ptr::to(&mut rt::scoped(string::with_value(source, rt::zeroed!(allocator<i8>))).0)));
        // Normally this would be an external string or whatever, we don't have to
        // worry about it for now.
        self.m().source_string = InternalTestWithIsolate::factory(self)
            .new_string_from_utf8(string_view::from_value(source), AllocationType::Young)
            .to_handle_checked();
        self.m().script = self.parse_info.create_script_local_isolate(
            self.local_isolate(),
            DirectHandle::from_handle_internalized_string(self.local_factory().empty_string()),
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
            NativesFlag::NOT_NATIVES_CODE,
        );
        self.parse_info
            .set_character_stream(ScannerStream::for_testing_u16(utf16_source.data_mut(), utf16_source.size()));
        rt::object!(parser = Parser::construct(self.local_isolate(), self.parse_info()));
        parser.initialize_empty_scope_chain(self.parse_info());
        parser.parse_on_background(
            self.local_isolate(),
            self.parse_info(),
            DirectHandle::from_handle(self.script),
            0,
            0,
            FUNCTION_LITERAL_ID_TOP_LEVEL,
        );
        DeclarationScope::allocate_scope_infos_local_isolate(
            self.parse_info(),
            DirectHandle::from_handle(self.script),
            self.local_isolate(),
        );
        // Create the SFI list on the script so that SFI set_script works.
        let infos = <DirectHandle<WeakFixedArray>>::from_handle(
            self.local_factory()
                .new_weak_fixed_array(self.parse_info().max_info_id().wrapping_add(1) as u32, AllocationType::Old),
        );
        self.script.set_infos(infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.parse_info().literal()
    }

    #[inline]
    pub unsafe fn parse_info(&self) -> Ptr<ParseInfo> { self.parse_info.p() }

    #[inline]
    pub unsafe fn script(&self) -> DirectHandle<Script> { DirectHandle::from_handle(self.script) }

    #[inline]
    pub unsafe fn local_isolate(&self) -> Ptr<LocalIsolate> { self.local_isolate }

    #[inline]
    pub unsafe fn local_factory(&self) -> Ptr<LocalFactory> { self.local_isolate().factory() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest),
    pub delete: unsafe fn(*mut LocalFactoryTest),
    pub set_up: unsafe fn(*mut LocalFactoryTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTest),
    pub test_body: unsafe fn(*mut LocalFactoryTest),
    pub setup: unsafe fn(*mut LocalFactoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_VTABLE: rt::Const<(rt::VTable<LocalFactoryTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestVtable {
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
pub struct LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest, base: LocalFactoryTest);

impl LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest {
    pub unsafe fn test_body(&self) {
        let string_vector = static_one_byte_vector::<4>(Ptr::new(rt::literal(b"foo\0")));
        let string: DirectHandle<String> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            let local_string =
                Handle_2::<String>::from_handle(self.local_factory().internalize_string_u8(string_vector));
            <DirectHandle<String>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(local_string),
            )
        };
        expect_true!(
            string.is_one_byte_equal_to(string_view::of(c"foo")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"string->IsOneByteEqualTo(\"foo\")",
            128
        );
        expect_true!(
            is_internalized_string_heap_object(string.deref().base),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"IsInternalizedString(*string)",
            129
        );
        let same_string = InternalTestWithIsolate::isolate(self)
            .factory()
            .new_string_from_one_byte(string_vector, AllocationType::Young)
            .to_handle_checked();
        expect_ne_4!(
            Ptr::to(&mut string.deref()),
            Ptr::to(&mut same_string.deref()),
            String,
            c"*string",
            c"*same_string",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            135
        );
        expect_false!(
            is_internalized_string_heap_object(same_string.deref().base),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"IsInternalizedString(*same_string)",
            136
        );
        let internalized_string = <DirectHandle<String>>::from_handle(
            InternalTestWithIsolate::isolate(self).factory().internalize_string_string(same_string),
        );
        expect_eq_2!(
            Ptr::to(&mut string.deref()),
            Ptr::to(&mut internalized_string.deref()),
            Tagged<String>,
            Tagged<String>,
            c"*string",
            c"*internalized_string",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            140
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneByteInternalizedString_IsAddedToStringTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_local_factory_test(), SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 115), SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest>(TestFactoryImpl::<LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest>::new_local_factory_test_one_byte_internalized_string_is_added_to_string_table_test())).0).release().cast())
    };
}

impl LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_IS_ADDED_TO_STRING_TABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest),
    pub delete: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest),
    pub setup: unsafe fn(
        *mut LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_IS_ADDED_TO_STRING_TABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTestVtable {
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
pub struct LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest, base: LocalFactoryTest);

impl LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest {
    pub unsafe fn test_body(&self) {
        let string_vector = static_one_byte_vector::<4>(Ptr::new(rt::literal(b"foo\0")));
        let string_1: DirectHandle<String>;
        let string_2: DirectHandle<String>;
        {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            let local_string_1 =
                Handle_2::<String>::from_handle(self.local_factory().internalize_string_u8(string_vector));
            let local_string_2 =
                Handle_2::<String>::from_handle(self.local_factory().internalize_string_u8(string_vector));
            string_1 = <DirectHandle<String>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(local_string_1),
            );
            string_2 = <DirectHandle<String>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(local_string_2),
            );
        }
        expect_true!(
            string_1.is_one_byte_equal_to(string_view::of(c"foo")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"string_1->IsOneByteEqualTo(\"foo\")",
            160
        );
        expect_true!(
            is_internalized_string_heap_object(string_1.deref().base),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"IsInternalizedString(*string_1)",
            161
        );
        expect_eq_2!(
            Ptr::to(&mut string_1.deref()),
            Ptr::to(&mut string_2.deref()),
            Tagged<String>,
            Tagged<String>,
            c"*string_1",
            c"*string_2",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            162
        );
    }
}

pub static LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_one_byte_internalized_string_duplicate_is_deduplicated_test_test_info() {
    *LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"OneByteInternalizedString_DuplicateIsDeduplicated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 143)).0), get_type_id_local_factory_test(), SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 143), SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 143), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest>(TestFactoryImpl::<LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest>::new_local_factory_test_one_byte_internalized_string_duplicate_is_deduplicated_test())).0).release().cast())
    };
}

impl LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest),
    pub delete: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest),
    pub setup: unsafe fn(
        *mut LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTestVtable {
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
pub struct LocalFactoryTestAstRawStringIsInternalizedTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestAstRawStringIsInternalizedTest, base: LocalFactoryTest);

impl LocalFactoryTestAstRawStringIsInternalizedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_value_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
            )
        );
        let raw_string = ast_value_factory.get_one_byte_string_str(c"foo".p());
        let string: DirectHandle<String> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            ast_value_factory.internalize(self.local_isolate());
            <DirectHandle<String>>::from_handle_internalized_string(
                self.local_isolate().heap_mut().new_persistent_handle_object(raw_string.string()),
            )
        };
        expect_true!(
            string.is_one_byte_equal_to(string_view::of(c"foo")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"string->IsOneByteEqualTo(\"foo\")",
            180
        );
        expect_true_2!(
            is_internalized_string_heap_object(string.deref().base),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"IsInternalizedString(*string)",
            181
        );
    }
}

pub static LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_local_factory_test_ast_raw_string_is_internalized_test_test_info() {
    *LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"AstRawString_IsInternalized".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_local_factory_test(), SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 165), SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestAstRawStringIsInternalizedTest>(TestFactoryImpl::<LocalFactoryTestAstRawStringIsInternalizedTest>::new_local_factory_test_ast_raw_string_is_internalized_test())).0).release().cast())
    };
}

impl LocalFactoryTestAstRawStringIsInternalizedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestAstRawStringIsInternalizedTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestAstRawStringIsInternalizedTest),
    pub delete: unsafe fn(*mut LocalFactoryTestAstRawStringIsInternalizedTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestAstRawStringIsInternalizedTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestAstRawStringIsInternalizedTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestAstRawStringIsInternalizedTest),
    pub setup: unsafe fn(*mut LocalFactoryTestAstRawStringIsInternalizedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestAstRawStringIsInternalizedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestAstRawStringIsInternalizedTestVtable {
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
pub struct LocalFactoryTestAstConsStringCreatesConsStringTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestAstConsStringCreatesConsStringTest, base: LocalFactoryTest);

impl LocalFactoryTestAstConsStringCreatesConsStringTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            ast_value_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
            )
        );
        let string: DirectHandle<String> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            let foo_string = ast_value_factory.get_one_byte_string_str(c"foo".p());
            let bar_string = ast_value_factory.get_one_byte_string_str(c"bar-plus-padding-for-length".p());
            let foobar_string = ast_value_factory.new_cons_string_with_str1(foo_string, bar_string);
            ast_value_factory.internalize(self.local_isolate());
            <DirectHandle<String>>::from_handle(
                self.local_isolate()
                    .heap_mut()
                    .new_persistent_handle_object(foobar_string.get_string(self.local_isolate())),
            )
        };
        expect_true!(
            is_cons_string(string.deref().base),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"IsConsString(*string)",
            204
        );
        expect_true_2!(
            string.arrow().arrow().arrow().equals(
                InternalTestWithIsolate::isolate(self)
                    .factory()
                    .new_string_from_static_chars::<31>(
                        Ptr::new(rt::literal(b"foobar-plus-padding-for-length\0")),
                        AllocationType::Young
                    )
                    .deref()
            ),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"string->Equals(*isolate()->factory()->NewStringFromStaticChars( \"foobar-plus-padding-for-length\"))",
            206
        );
    }
}

pub static LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_local_factory_test_ast_cons_string_creates_cons_string_test_test_info() {
    *LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"AstConsString_CreatesConsString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_local_factory_test(), SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 184), SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestAstConsStringCreatesConsStringTest>(TestFactoryImpl::<LocalFactoryTestAstConsStringCreatesConsStringTest>::new_local_factory_test_ast_cons_string_creates_cons_string_test())).0).release().cast())
    };
}

impl LocalFactoryTestAstConsStringCreatesConsStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestAstConsStringCreatesConsStringTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestAstConsStringCreatesConsStringTest),
    pub delete: unsafe fn(*mut LocalFactoryTestAstConsStringCreatesConsStringTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestAstConsStringCreatesConsStringTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestAstConsStringCreatesConsStringTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestAstConsStringCreatesConsStringTest),
    pub setup: unsafe fn(*mut LocalFactoryTestAstConsStringCreatesConsStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestAstConsStringCreatesConsStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestAstConsStringCreatesConsStringTestVtable {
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
pub struct LocalFactoryTestEmptyScriptTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestEmptyScriptTest, base: LocalFactoryTest);

impl LocalFactoryTestEmptyScriptTest {
    pub unsafe fn test_body(&self) {
        let program = self.parse_program(Ptr::new(rt::EMPTY.as_ptr()));
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            <DirectHandle<SharedFunctionInfo>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(
                    self.local_factory().new_shared_function_info_for_literal::<LocalIsolate>(
                        program,
                        self.script(),
                        true,
                    ),
                ),
            )
        };
        let root_sfi = shared;
        expect_eq_2!(
            Ptr::to(&mut root_sfi.function_literal_id(RELAXED_LOAD)),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"root_sfi->function_literal_id(kRelaxedLoad)",
            c"0",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            222
        );
    }
}

pub static LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_empty_script_test_test_info() {
    *LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyScript".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    209,
                ))
                .0,
            ),
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                209,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                209,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestEmptyScriptTest>(
                    TestFactoryImpl::<LocalFactoryTestEmptyScriptTest>::new_local_factory_test_empty_script_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalFactoryTestEmptyScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestEmptyScriptTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestEmptyScriptTest),
    pub delete: unsafe fn(*mut LocalFactoryTestEmptyScriptTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestEmptyScriptTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestEmptyScriptTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestEmptyScriptTest),
    pub setup: unsafe fn(*mut LocalFactoryTestEmptyScriptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_VTABLE: rt::Const<
    (rt::VTable<LocalFactoryTestEmptyScriptTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestEmptyScriptTestVtable {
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
pub struct LocalFactoryTestLazyFunctionTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestLazyFunctionTest, base: LocalFactoryTest);

impl LocalFactoryTestLazyFunctionTest {
    pub unsafe fn test_body(&self) {
        let program = self.parse_program(c"function lazy() {}".p());
        let lazy = program.scope().declarations().at_for_test(0).as_function_declaration().fun();
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            <DirectHandle<SharedFunctionInfo>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(
                    self.local_factory().new_shared_function_info_for_literal::<LocalIsolate>(
                        lazy,
                        self.script(),
                        true,
                    ),
                ),
            )
        };
        let lazy_sfi = shared;
        expect_eq!(
            Ptr::to(&mut lazy_sfi.function_literal_id(RELAXED_LOAD)),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"lazy_sfi->function_literal_id(kRelaxedLoad)",
            c"1",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            242
        );
        expect_true!(
            lazy_sfi.name().is_one_byte_equal_to(string_view::of(c"lazy")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"lazy_sfi->Name()->IsOneByteEqualTo(\"lazy\")",
            243
        );
        expect_false!(
            lazy_sfi.is_compiled(),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"lazy_sfi->is_compiled()",
            244
        );
        expect_true_2!(
            lazy_sfi
                .has_uncompiled_data_without_preparse_data(IsolateForSandbox::from_local_isolate(self.local_isolate())),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"lazy_sfi->HasUncompiledDataWithoutPreparseData(local_isolate())",
            245
        );
    }
}

pub static LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_lazy_function_test_test_info() {
    *LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LazyFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    225,
                ))
                .0,
            ),
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                225,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                225,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestLazyFunctionTest>(
                    TestFactoryImpl::<LocalFactoryTestLazyFunctionTest>::new_local_factory_test_lazy_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalFactoryTestLazyFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestLazyFunctionTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestLazyFunctionTest),
    pub delete: unsafe fn(*mut LocalFactoryTestLazyFunctionTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestLazyFunctionTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestLazyFunctionTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestLazyFunctionTest),
    pub setup: unsafe fn(*mut LocalFactoryTestLazyFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestLazyFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestLazyFunctionTestVtable {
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
pub struct LocalFactoryTestEagerFunctionTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestEagerFunctionTest, base: LocalFactoryTest);

impl LocalFactoryTestEagerFunctionTest {
    pub unsafe fn test_body(&self) {
        let program = self.parse_program(c"(function eager() {})".p());
        // Rewritten to `.result = (function eager() {}); return .result`
        let eager = (*program.body().at(0))
            .as_expression_statement()
            .expression()
            .as_assignment()
            .value()
            .as_function_literal_mut();
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            <DirectHandle<SharedFunctionInfo>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(
                    self.local_factory().new_shared_function_info_for_literal::<LocalIsolate>(
                        eager,
                        self.script(),
                        true,
                    ),
                ),
            )
        };
        let eager_sfi = shared;
        expect_eq!(
            Ptr::to(&mut eager_sfi.function_literal_id(RELAXED_LOAD)),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"eager_sfi->function_literal_id(kRelaxedLoad)",
            c"1",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            269
        );
        expect_true!(
            eager_sfi.name().is_one_byte_equal_to(string_view::of(c"eager")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"eager_sfi->Name()->IsOneByteEqualTo(\"eager\")",
            270
        );
        expect_false!(
            eager_sfi.has_uncompiled_data(IsolateForSandbox::from_local_isolate(self.local_isolate())),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"eager_sfi->HasUncompiledData(local_isolate())",
            271
        );
        // TODO(leszeks): Add compilation support and enable these checks.
        // EXPECT_TRUE(eager_sfi->is_compiled());
        // EXPECT_TRUE(eager_sfi->has_bytecode_array());
    }
}

pub static LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_eager_function_test_test_info() {
    *LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EagerFunction".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    248,
                ))
                .0,
            ),
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                248,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".p(),
                248,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestEagerFunctionTest>(
                    TestFactoryImpl::<LocalFactoryTestEagerFunctionTest>::new_local_factory_test_eager_function_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LocalFactoryTestEagerFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestEagerFunctionTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestEagerFunctionTest),
    pub delete: unsafe fn(*mut LocalFactoryTestEagerFunctionTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestEagerFunctionTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestEagerFunctionTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestEagerFunctionTest),
    pub setup: unsafe fn(*mut LocalFactoryTestEagerFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestEagerFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestEagerFunctionTestVtable {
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
pub struct LocalFactoryTestImplicitNameFunctionTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestImplicitNameFunctionTest, base: LocalFactoryTest);

impl LocalFactoryTestImplicitNameFunctionTest {
    pub unsafe fn test_body(&self) {
        let program = self.parse_program(c"let implicit_name = function() {}".p());
        let implicit_name = (*(*program.body().at(0)).as_block().statements().at(0))
            .as_expression_statement()
            .expression()
            .as_assignment()
            .value()
            .as_function_literal_mut();
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            <DirectHandle<SharedFunctionInfo>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(
                    self.local_factory().new_shared_function_info_for_literal::<LocalIsolate>(
                        implicit_name,
                        self.script(),
                        true,
                    ),
                ),
            )
        };
        let implicit_name_sfi = shared;
        expect_eq!(
            Ptr::to(&mut implicit_name_sfi.function_literal_id(RELAXED_LOAD)),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"implicit_name_sfi->function_literal_id(kRelaxedLoad)",
            c"1",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            300
        );
        expect_true_2!(
            implicit_name_sfi.name().is_one_byte_equal_to(string_view::of(c"implicit_name")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"implicit_name_sfi->Name()->IsOneByteEqualTo(\"implicit_name\")",
            301
        );
    }
}

pub static LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_implicit_name_function_test_test_info() {
    *LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"ImplicitNameFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 277)).0), get_type_id_local_factory_test(), SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 277), SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 277), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestImplicitNameFunctionTest>(TestFactoryImpl::<LocalFactoryTestImplicitNameFunctionTest>::new_local_factory_test_implicit_name_function_test())).0).release().cast())
    };
}

impl LocalFactoryTestImplicitNameFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestImplicitNameFunctionTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestImplicitNameFunctionTest),
    pub delete: unsafe fn(*mut LocalFactoryTestImplicitNameFunctionTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestImplicitNameFunctionTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestImplicitNameFunctionTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestImplicitNameFunctionTest),
    pub setup: unsafe fn(*mut LocalFactoryTestImplicitNameFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestImplicitNameFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestImplicitNameFunctionTestVtable {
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
pub struct LocalFactoryTestGCDuringPublishTest {
    pub base: LocalFactoryTest,
}

rt::derives!(LocalFactoryTestGCDuringPublishTest, base: LocalFactoryTest);

impl LocalFactoryTestGCDuringPublishTest {
    pub unsafe fn test_body(&self) {
        let program = self.parse_program(c"let implicit_name = function() {}".p());
        let implicit_name = (*(*program.body().at(0)).as_block().statements().at(0))
            .as_expression_statement()
            .expression()
            .as_assignment()
            .value()
            .as_function_literal_mut();
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(handle_scope = LocalHandleScope::construct(self.local_isolate()));
            <DirectHandle<SharedFunctionInfo>>::from_handle(
                self.local_isolate().heap_mut().new_persistent_handle_object(
                    self.local_factory().new_shared_function_info_for_literal::<LocalIsolate>(
                        implicit_name,
                        self.script(),
                        true,
                    ),
                ),
            )
        };
        let implicit_name_sfi = shared;
        expect_eq!(
            Ptr::to(&mut implicit_name_sfi.function_literal_id(RELAXED_LOAD)),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"implicit_name_sfi->function_literal_id(kRelaxedLoad)",
            c"1",
            c"../../test/unittests/heap/local-factory-unittest.cc",
            327
        );
        expect_true_2!(
            implicit_name_sfi.name().is_one_byte_equal_to(string_view::of(c"implicit_name")),
            c"../../test/unittests/heap/local-factory-unittest.cc",
            c"implicit_name_sfi->Name()->IsOneByteEqualTo(\"implicit_name\")",
            328
        );
    }
}

pub static LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_gc_during_publish_test_test_info() {
    *LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalFactoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"GCDuringPublish".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-factory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 304)).0), get_type_id_local_factory_test(), SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 304), SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-factory-unittest.cc".p(), 304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalFactoryTestGCDuringPublishTest>(TestFactoryImpl::<LocalFactoryTestGCDuringPublishTest>::new_local_factory_test_gc_during_publish_test())).0).release().cast())
    };
}

impl LocalFactoryTestGCDuringPublishTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LocalFactoryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LocalFactoryTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestGCDuringPublishTestVtable {
    pub destroy: unsafe fn(*mut LocalFactoryTestGCDuringPublishTest),
    pub delete: unsafe fn(*mut LocalFactoryTestGCDuringPublishTest),
    pub set_up: unsafe fn(*mut LocalFactoryTestGCDuringPublishTest),
    pub tear_down: unsafe fn(*mut LocalFactoryTestGCDuringPublishTest),
    pub test_body: unsafe fn(*mut LocalFactoryTestGCDuringPublishTest),
    pub setup: unsafe fn(*mut LocalFactoryTestGCDuringPublishTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTestGCDuringPublishTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalFactoryTestGCDuringPublishTestVtable {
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
