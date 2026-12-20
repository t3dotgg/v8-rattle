// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-factory-unittest.cc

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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorU16Allocator;
use crate::src::ast::ast::{Assignment, AstNode, Block, Declaration, FunctionDeclaration, FunctionLiteral, Statement};
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::threaded_list::ThreadedListBase;
use crate::src::base::vector::{ConstVector, static_one_byte_vector, vector_of_with_size};
use crate::src::common::globals::{
    AllocationType, FUNCTION_LITERAL_ID_TOP_LEVEL, NativesFlag, RELAXED_LOAD, REPLMode, construct_language_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::heap_object::{is_cons_string, is_internalized_string_heap_object};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode_decoder::{DecoderTraitsUtf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::src::zone::zone_list::ZoneList;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_local_factory_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_tagged,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use crate::third_party::utf8_decoder::utf8_decoder::Utf8DfaDecoder;

pub unsafe fn decode_utf8(ret: *mut VectorU16Allocator, string: *const basic_string<i8>) {
    if <basic_string<i8>>::empty(string) {
        *ret = VectorU16Allocator::new();
        return;
    }
    let utf8_data = ConstVector::<u8>::cast::<i8>(vector_of_with_size::<*const i8, ConstVector<i8>>(
        <basic_string<i8>>::data(string),
        <basic_string<i8>>::length(string),
    ));
    rt::local!(decoder = Utf8Decoder::construct(utf8_data));
    VectorU16Allocator::construct(ret, (*decoder).base.utf16_length() as usize);
    let _utf16 = rt::guard(ret);
    Utf8DecoderBase::<Utf8Decoder>::decode_u16::<
        { Utf8DfaDecoder::ACCEPT },
        Utf8DfaDecoder,
        { DecoderTraitsUtf8Decoder::ALLOW_INCOMPLETE_SEQUENCES },
    >(decoder as *mut Utf8DecoderBase<Utf8Decoder>, VectorU16Allocator::index(ret, 0), utf8_data);
    core::mem::forget(_utf16);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest {
    pub base: WithZoneMixinTestWithIsolate,
    pub save_flags: SaveFlags,
    pub state: UnoptimizedCompileState,
    pub reusable_state: ReusableUnoptimizedCompileState,
    pub parse_info: ParseInfo,
    pub local_isolate: *mut LocalIsolate,
    pub source_string: Handle<String>,
    pub script: Handle<Script>,
}

impl LocalFactoryTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const LOCAL_FACTORY_TEST_VTABLE.0.0.slots as *const rt::Table;
        ParseInfo::destroy(&raw mut (*this).parse_info);
        ReusableUnoptimizedCompileState::destroy(&raw mut (*this).reusable_state);
        UnoptimizedCompileState::destroy(&raw mut (*this).state);
        SaveFlags::destroy(&raw mut (*this).save_flags);
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const LOCAL_FACTORY_TEST_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::construct(&raw mut (*this).save_flags);
        (*this).state = UnoptimizedCompileState::new();
        ReusableUnoptimizedCompileState::construct(
            &raw mut (*this).reusable_state,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        ParseInfo::construct(
            &raw mut (*this).parse_info,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            UnoptimizedCompileFlags::for_toplevel_compile(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                true,
                construct_language_mode((*V8_FLAGS.p()).use_strict.to_bool()),
                REPLMode::No,
                ScriptType::Classic,
                (*V8_FLAGS.p()).lazy.to_bool(),
            ),
            &raw mut (*this).state,
            &raw mut (*this).reusable_state,
        );
        (*this).local_isolate = Isolate::main_thread_local_isolate(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        (*this).source_string = Handle::<String>::new();
        (*this).script = Handle::<Script>::new();
    }

    #[inline]
    pub unsafe fn parse_program(this: *mut Self, source: *const i8) -> *mut FunctionLiteral {
        rt::local!(utf16_source, VectorU16Allocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), source, rt::zeroed!(allocator<i8>));
            decode_utf8(utf16_source, t.live());
        }
        let _utf16_source = rt::guard(utf16_source);
        // Normally this would be an external string or whatever, we don't have to
        // worry about it for now.
        (*this).source_string = Factory::new_string_from_utf8(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::factory(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            basic_string_view::<i8, CharTraitsI8>::from_s(source),
            AllocationType::Young,
        )
        .to_handle_checked();
        (*this).script = ParseInfo::create_script::<LocalIsolate, LocalFactory>(
            &raw mut (*this).parse_info,
            Self::local_isolate(this),
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<LocalFactory>::empty_string(
                Self::local_factory(this) as *mut FactoryBase<LocalFactory>,
            )),
            MaybeDirectHandle::<FixedArray>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            ScriptOriginOptions::with_is_shared_cross_origin(false, false, false, false),
            NativesFlag::NOT_NATIVES_CODE,
        );
        ParseInfo::set_character_stream(
            &raw mut (*this).parse_info,
            ScannerStream::for_testing_u16(
                VectorU16Allocator::data(utf16_source),
                VectorU16Allocator::size(utf16_source),
            ),
        );
        rt::object!(parser = Parser::construct(Self::local_isolate(this), Self::parse_info(this)));
        Parser::initialize_empty_scope_chain(parser, Self::parse_info(this));
        Parser::parse_on_background(
            parser,
            Self::local_isolate(this),
            Self::parse_info(this),
            DirectHandle::<Script>::from_handle((*this).script),
            0,
            0,
            FUNCTION_LITERAL_ID_TOP_LEVEL,
        );
        DeclarationScope::allocate_scope_infos_local_isolate(
            Self::parse_info(this),
            DirectHandle::<Script>::from_handle((*this).script),
            Self::local_isolate(this),
        );
        // Create the SFI list on the script so that SFI set_script works.
        let infos = DirectHandle::<WeakFixedArray>::from_handle(FactoryBase::<LocalFactory>::new_weak_fixed_array(
            Self::local_factory(this) as *mut FactoryBase<LocalFactory>,
            ParseInfo::max_info_id(Self::parse_info(this)).wrapping_add(1) as u32,
            AllocationType::Old,
        ));
        Script::set_infos((*this).script.arrow().arrow(), infos.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        ParseInfo::literal(Self::parse_info(this))
    }

    #[inline]
    pub unsafe fn parse_info(this: *mut Self) -> *mut ParseInfo { &raw mut (*this).parse_info }

    #[inline]
    pub unsafe fn script(this: *mut Self) -> DirectHandle<Script> {
        DirectHandle::<Script>::from_handle((*this).script)
    }

    #[inline]
    pub unsafe fn local_isolate(this: *mut Self) -> *mut LocalIsolate { (*this).local_isolate }

    #[inline]
    pub unsafe fn local_factory(this: *mut Self) -> *mut LocalFactory {
        LocalIsolate::factory(Self::local_isolate(this))
    }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestVtable {
        destroy: LocalFactoryTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTest::destroy(p0);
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
pub struct LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let string_vector = static_one_byte_vector::<4>(rt::literal(b"foo\0"));
        let string: DirectHandle<String> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            let local_string = Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<LocalFactory>::internalize_string_u8::<LocalIsolate>(
                    LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>,
                    string_vector,
                ),
            );
            DirectHandle::<String>::from_handle(LocalHeap::new_persistent_handle_object::<String>(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                local_string,
            ))
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        string.arrow().arrow().arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"foo".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string->IsOneByteEqualTo(\"foo\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let same_string = FactoryBase::<Factory>::new_string_from_one_byte(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )) as *mut FactoryBase<Factory>,
            string_vector,
            AllocationType::Young,
        )
        .to_handle_checked();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_tagged::<String>(
                &raw mut gtest_ar,
                c"*string".as_ptr(),
                c"*same_string".as_ptr(),
                &string.deref(),
                &same_string.deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        same_string.deref().base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*same_string)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let internalized_string = DirectHandle::<String>::from_handle(Factory::internalize_string_string(
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )),
            same_string,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<String>, Tagged<String>>(
                &raw mut gtest_ar,
                c"*string".as_ptr(),
                c"*internalized_string".as_ptr(),
                &string.deref(),
                &internalized_string.deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneByteInternalizedString_IsAddedToStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                115,
            ),
            UniquePtrLocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest>>(TestFactoryImplVtable::<LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest>::new_local_factory_test_one_byte_internalized_string_is_added_to_string_table_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_IS_ADDED_TO_STRING_TABLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTestVtable {
        destroy: LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestOneByteInternalizedStringIsAddedToStringTableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let string_vector = static_one_byte_vector::<4>(rt::literal(b"foo\0"));
        let string_1: DirectHandle<String>;
        let string_2: DirectHandle<String>;
        {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            let local_string_1 = Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<LocalFactory>::internalize_string_u8::<LocalIsolate>(
                    LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>,
                    string_vector,
                ),
            );
            let local_string_2 = Handle::<String>::from_handle::<InternalizedString>(
                FactoryBase::<LocalFactory>::internalize_string_u8::<LocalIsolate>(
                    LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>,
                    string_vector,
                ),
            );
            string_1 = DirectHandle::<String>::from_handle(LocalHeap::new_persistent_handle_object::<String>(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                local_string_1,
            ));
            string_2 = DirectHandle::<String>::from_handle(LocalHeap::new_persistent_handle_object::<String>(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                local_string_2,
            ));
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        string_1.arrow().arrow().arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"foo".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_1->IsOneByteEqualTo(\"foo\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        string_1.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*string_1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Tagged<String>, Tagged<String>>(
                &raw mut gtest_ar,
                c"*string_1".as_ptr(),
                c"*string_2".as_ptr(),
                &string_1.deref(),
                &string_2.deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_one_byte_internalized_string_duplicate_is_deduplicated_test_test_info() {
    *LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneByteInternalizedString_DuplicateIsDeduplicated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    143,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                143,
            ),
            UniquePtrLocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest>>(TestFactoryImplVtable::<LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest>::new_local_factory_test_one_byte_internalized_string_duplicate_is_deduplicated_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_ONE_BYTE_INTERNALIZED_STRING_DUPLICATE_IS_DEDUPLICATED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTestVtable {
        destroy: LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestOneByteInternalizedStringDuplicateIsDeduplicatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestAstRawStringIsInternalizedTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestAstRawStringIsInternalizedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_value_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let raw_string = AstValueFactory::get_one_byte_string_str(ast_value_factory, c"foo".as_ptr());
        let string: DirectHandle<String> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            AstValueFactory::internalize::<LocalIsolate, LocalFactory>(
                ast_value_factory,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            DirectHandle::<String>::from_handle_internalized_string(LocalHeap::new_persistent_handle_object::<
                InternalizedString,
            >(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                AstRawString::string(raw_string),
            ))
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        string.arrow().arrow().arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"foo".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string->IsOneByteEqualTo(\"foo\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_internalized_string_heap_object(
                        string.deref().base
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_local_factory_test_ast_raw_string_is_internalized_test_test_info() {
    *LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestAstRawStringIsInternalizedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AstRawString_IsInternalized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrLocalFactoryTestAstRawStringIsInternalizedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestAstRawStringIsInternalizedTest>>(TestFactoryImplVtable::<LocalFactoryTestAstRawStringIsInternalizedTest>::new_local_factory_test_ast_raw_string_is_internalized_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestAstRawStringIsInternalizedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_AST_RAW_STRING_IS_INTERNALIZED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestAstRawStringIsInternalizedTestVtable {
        destroy: LocalFactoryTestAstRawStringIsInternalizedTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestAstRawStringIsInternalizedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestAstRawStringIsInternalizedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestAstConsStringCreatesConsStringTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestAstConsStringCreatesConsStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            ast_value_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let string: DirectHandle<String> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            let foo_string = AstValueFactory::get_one_byte_string_str(ast_value_factory, c"foo".as_ptr());
            let bar_string =
                AstValueFactory::get_one_byte_string_str(ast_value_factory, c"bar-plus-padding-for-length".as_ptr());
            let foobar_string = AstValueFactory::new_cons_string_with_str1(ast_value_factory, foo_string, bar_string);
            AstValueFactory::internalize::<LocalIsolate, LocalFactory>(
                ast_value_factory,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            DirectHandle::<String>::from_handle(LocalHeap::new_persistent_handle_object::<String>(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                AstConsString::get_string::<LocalIsolate, LocalFactory>(
                    foobar_string,
                    LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
                ),
            ))
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_cons_string(string.deref().base)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsConsString(*string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::equals(
                        string.arrow().arrow().arrow(),
                        Factory::new_string_from_static_chars::<31>(
                            Isolate::factory(WithInternalIsolateMixin::<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >::isolate(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixinVtable<
                                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                    >,
                                >
                            )),
                            rt::literal(b"foobar-plus-padding-for-length\0"),
                            AllocationType::Young
                        )
                        .deref()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"string->Equals(*isolate()->factory()->NewStringFromStaticChars( \"foobar-plus-padding-for-length\"))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_local_factory_test_ast_cons_string_creates_cons_string_test_test_info() {
    *LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestAstConsStringCreatesConsStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AstConsString_CreatesConsString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                184,
            ),
            UniquePtrLocalFactoryTestAstConsStringCreatesConsStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestAstConsStringCreatesConsStringTest>>(TestFactoryImplVtable::<LocalFactoryTestAstConsStringCreatesConsStringTest>::new_local_factory_test_ast_cons_string_creates_cons_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestAstConsStringCreatesConsStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_AST_CONS_STRING_CREATES_CONS_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestAstConsStringCreatesConsStringTestVtable {
        destroy: LocalFactoryTestAstConsStringCreatesConsStringTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestAstConsStringCreatesConsStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestAstConsStringCreatesConsStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestEmptyScriptTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestEmptyScriptTest {
    pub unsafe fn test_body(this: *mut Self) {
        let program = LocalFactoryTest::parse_program(this as *mut LocalFactoryTest, rt::EMPTY.as_ptr());
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            DirectHandle::<SharedFunctionInfo>::from_handle(
                LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    FactoryBase::<LocalFactory>::new_shared_function_info_for_literal::<LocalIsolate>(
                        LocalFactoryTest::local_factory(this as *mut LocalFactoryTest)
                            as *mut FactoryBase<LocalFactory>,
                        program,
                        LocalFactoryTest::script(this as *mut LocalFactoryTest),
                        true,
                    ),
                ),
            )
        };
        let root_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"root_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"0".as_ptr(),
                &SharedFunctionInfo::function_literal_id(root_sfi.arrow().arrow().arrow(), RELAXED_LOAD),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_empty_script_test_test_info() {
    *LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestEmptyScriptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyScript".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrLocalFactoryTestEmptyScriptTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestEmptyScriptTest>>(
                    TestFactoryImplVtable::<LocalFactoryTestEmptyScriptTest>::new_local_factory_test_empty_script_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestEmptyScriptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_EMPTY_SCRIPT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestEmptyScriptTestVtable {
        destroy: LocalFactoryTestEmptyScriptTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestEmptyScriptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestEmptyScriptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestLazyFunctionTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestLazyFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let program = LocalFactoryTest::parse_program(this as *mut LocalFactoryTest, c"function lazy() {}".as_ptr());
        let lazy =
            FunctionDeclaration::fun(AstNode::as_function_declaration(<ThreadedListBase<Declaration>>::at_for_test(
                Scope::declarations(FunctionLiteral::scope(program) as *mut Scope),
                0,
            ) as *mut AstNode));
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            DirectHandle::<SharedFunctionInfo>::from_handle(
                LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    FactoryBase::<LocalFactory>::new_shared_function_info_for_literal::<LocalIsolate>(
                        LocalFactoryTest::local_factory(this as *mut LocalFactoryTest)
                            as *mut FactoryBase<LocalFactory>,
                        lazy,
                        LocalFactoryTest::script(this as *mut LocalFactoryTest),
                        true,
                    ),
                ),
            )
        };
        let lazy_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"lazy_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(lazy_sfi.arrow().arrow().arrow(), RELAXED_LOAD),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        SharedFunctionInfo::name(lazy_sfi.arrow().arrow().arrow()).arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"lazy".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_sfi->Name()->IsOneByteEqualTo(\"lazy\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::is_compiled(
                        lazy_sfi.arrow().arrow().arrow()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_sfi->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        SharedFunctionInfo::has_uncompiled_data_without_preparse_data(
                            lazy_sfi.arrow().arrow().arrow(),
                            IsolateForSandbox::new::<LocalIsolate>(LocalFactoryTest::local_isolate(
                                this as *mut LocalFactoryTest
                            ))
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_sfi->HasUncompiledDataWithoutPreparseData(local_isolate())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_lazy_function_test_test_info() {
    *LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestLazyFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LazyFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    225,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                225,
            ),
            UniquePtrLocalFactoryTestLazyFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestLazyFunctionTest>>(TestFactoryImplVtable::<LocalFactoryTestLazyFunctionTest>::new_local_factory_test_lazy_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestLazyFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_LAZY_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestLazyFunctionTestVtable {
        destroy: LocalFactoryTestLazyFunctionTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestLazyFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestLazyFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestEagerFunctionTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestEagerFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let program = LocalFactoryTest::parse_program(this as *mut LocalFactoryTest, c"(function eager() {})".as_ptr());
        // Rewritten to `.result = (function eager() {}); return .result`
        let eager = AstNode::as_function_literal(Assignment::value(AstNode::as_assignment(
            (*AstNode::as_expression_statement(
                *ZoneList::<*mut Statement>::at(FunctionLiteral::body(program), 0) as *mut AstNode
            ))
            .expression() as *mut AstNode,
        )) as *mut AstNode);
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            DirectHandle::<SharedFunctionInfo>::from_handle(
                LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    FactoryBase::<LocalFactory>::new_shared_function_info_for_literal::<LocalIsolate>(
                        LocalFactoryTest::local_factory(this as *mut LocalFactoryTest)
                            as *mut FactoryBase<LocalFactory>,
                        eager,
                        LocalFactoryTest::script(this as *mut LocalFactoryTest),
                        true,
                    ),
                ),
            )
        };
        let eager_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"eager_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(eager_sfi.arrow().arrow().arrow(), RELAXED_LOAD),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        SharedFunctionInfo::name(eager_sfi.arrow().arrow().arrow()).arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"eager".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        270,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eager_sfi->Name()->IsOneByteEqualTo(\"eager\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SharedFunctionInfo::has_uncompiled_data(
                        eager_sfi.arrow().arrow().arrow(),
                        IsolateForSandbox::new::<LocalIsolate>(LocalFactoryTest::local_isolate(
                            this as *mut LocalFactoryTest
                        ))
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        271,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eager_sfi->HasUncompiledData(local_isolate())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // TODO(leszeks): Add compilation support and enable these checks.
        // EXPECT_TRUE(eager_sfi->is_compiled());
        // EXPECT_TRUE(eager_sfi->has_bytecode_array());
    }
}

pub static LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_eager_function_test_test_info() {
    *LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestEagerFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EagerFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrLocalFactoryTestEagerFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestEagerFunctionTest>>(TestFactoryImplVtable::<LocalFactoryTestEagerFunctionTest>::new_local_factory_test_eager_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestEagerFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_EAGER_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestEagerFunctionTestVtable {
        destroy: LocalFactoryTestEagerFunctionTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestEagerFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestEagerFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestImplicitNameFunctionTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestImplicitNameFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let program = LocalFactoryTest::parse_program(
            this as *mut LocalFactoryTest,
            c"let implicit_name = function() {}".as_ptr(),
        );
        let implicit_name = AstNode::as_function_literal(Assignment::value(AstNode::as_assignment(
            (*AstNode::as_expression_statement(*ZoneList::<*mut Statement>::at(
                Block::statements(AstNode::as_block(
                    *ZoneList::<*mut Statement>::at(FunctionLiteral::body(program), 0) as *mut AstNode,
                )),
                0,
            ) as *mut AstNode))
            .expression() as *mut AstNode,
        )) as *mut AstNode);
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            DirectHandle::<SharedFunctionInfo>::from_handle(
                LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    FactoryBase::<LocalFactory>::new_shared_function_info_for_literal::<LocalIsolate>(
                        LocalFactoryTest::local_factory(this as *mut LocalFactoryTest)
                            as *mut FactoryBase<LocalFactory>,
                        implicit_name,
                        LocalFactoryTest::script(this as *mut LocalFactoryTest),
                        true,
                    ),
                ),
            )
        };
        let implicit_name_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"implicit_name_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(implicit_name_sfi.arrow().arrow().arrow(), RELAXED_LOAD),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        SharedFunctionInfo::name(implicit_name_sfi.arrow().arrow().arrow()).arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"implicit_name".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        301,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"implicit_name_sfi->Name()->IsOneByteEqualTo(\"implicit_name\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_implicit_name_function_test_test_info() {
    *LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestImplicitNameFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ImplicitNameFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                277,
            ),
            UniquePtrLocalFactoryTestImplicitNameFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestImplicitNameFunctionTest>>(TestFactoryImplVtable::<LocalFactoryTestImplicitNameFunctionTest>::new_local_factory_test_implicit_name_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestImplicitNameFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_IMPLICIT_NAME_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestImplicitNameFunctionTestVtable {
        destroy: LocalFactoryTestImplicitNameFunctionTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestImplicitNameFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestImplicitNameFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTestGCDuringPublishTest {
    pub base: LocalFactoryTest,
}

impl LocalFactoryTestGCDuringPublishTest {
    pub unsafe fn test_body(this: *mut Self) {
        let program = LocalFactoryTest::parse_program(
            this as *mut LocalFactoryTest,
            c"let implicit_name = function() {}".as_ptr(),
        );
        let implicit_name = AstNode::as_function_literal(Assignment::value(AstNode::as_assignment(
            (*AstNode::as_expression_statement(*ZoneList::<*mut Statement>::at(
                Block::statements(AstNode::as_block(
                    *ZoneList::<*mut Statement>::at(FunctionLiteral::body(program), 0) as *mut AstNode,
                )),
                0,
            ) as *mut AstNode))
            .expression() as *mut AstNode,
        )) as *mut AstNode);
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::object!(
                handle_scope =
                    LocalHandleScope::construct(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest))
            );
            DirectHandle::<SharedFunctionInfo>::from_handle(
                LocalHeap::new_persistent_handle_object::<SharedFunctionInfo>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    FactoryBase::<LocalFactory>::new_shared_function_info_for_literal::<LocalIsolate>(
                        LocalFactoryTest::local_factory(this as *mut LocalFactoryTest)
                            as *mut FactoryBase<LocalFactory>,
                        implicit_name,
                        LocalFactoryTest::script(this as *mut LocalFactoryTest),
                        true,
                    ),
                ),
            )
        };
        let implicit_name_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"implicit_name_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(implicit_name_sfi.arrow().arrow().arrow(), RELAXED_LOAD),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(String::is_one_byte_equal_to(
                        SharedFunctionInfo::name(implicit_name_sfi.arrow().arrow().arrow()).arrow(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"implicit_name".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData
                        }
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        328,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"implicit_name_sfi->Name()->IsOneByteEqualTo(\"implicit_name\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_factory_test_gc_during_publish_test_test_info() {
    *LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLocalFactoryTestGCDuringPublishTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GCDuringPublish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            get_type_id_local_factory_test(),
            SuiteApiResolver::<LocalFactoryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<LocalFactoryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                304,
            ),
            UniquePtrLocalFactoryTestGCDuringPublishTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LocalFactoryTestGCDuringPublishTest>>(TestFactoryImplVtable::<LocalFactoryTestGCDuringPublishTest>::new_local_factory_test_gc_during_publish_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTestGCDuringPublishTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LocalFactoryTest::construct(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LOCAL_FACTORY_TEST_GC_DURING_PUBLISH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LocalFactoryTest::destroy(this as *mut LocalFactoryTest); }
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
    type_info: std::ptr::null(),
    slots: LocalFactoryTestGCDuringPublishTestVtable {
        destroy: LocalFactoryTestGCDuringPublishTest::destroy,
        delete: |p0| unsafe {
            LocalFactoryTestGCDuringPublishTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalFactoryTestGCDuringPublishTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
