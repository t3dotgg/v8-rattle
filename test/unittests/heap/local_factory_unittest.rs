// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-factory-unittest.cc

use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_script::script_type;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_86ae_286ae, make_unique_T_712, unique_ptr_036e, unique_ptr_1745, unique_ptr_2124, unique_ptr_31d9,
    unique_ptr_3ce8, unique_ptr_5857, unique_ptr_7fb4, unique_ptr_a3b6,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_u16;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast::{Assignment, AstNode, Block, FunctionDeclaration, FunctionLiteral, Statement};
use crate::src::ast::ast_value_factory::{AstConsString, AstRawString, AstValueFactory};
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::base::threaded_list::ThreadedListBase_Declaration_EmptyBase;
use crate::src::base::vector::{StaticOneByteVector, base_VectorOf_T_usize_249_128b5, base_Vector_d161b};
use crate::src::common::globals::{
    NOT_NATIVES_CODE, allocation_type, construct_language_mode, kFunctionLiteralIdTopLevel, kRelaxedLoad, repl_mode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::flags::save_flags::SaveFlags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::heap_object::{IsConsString, IsInternalizedString_Tagged_HeapObject};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parser::Parser;
use crate::src::parsing::scanner_character_streams::ScannerStream;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::strings::unicode_decoder::{DecoderTraits_Utf8Decoder, Utf8Decoder, Utf8DecoderBase};
use crate::src::zone::zone_list::ZoneList;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LocalFactoryTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_25aff,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn DecodeUtf8(ret: *mut vector_u16, string: *const string) {
    if string::__Cr_empty_const_672c8(string) {
        *ret = vector_u16::new();
        return;
    }
    let utf8_data = base_Vector_d161b::<u8>::base_cast_T_189_0723f::<i8>(base_VectorOf_T_usize_249_128b5::<i8>(
        string::__Cr_data_const_40dc9(string),
        string::__Cr_length_const_f9999(string),
    ));
    rt::local!(decoder, Utf8Decoder);
    Utf8Decoder::ctor(decoder, utf8_data);
    vector_u16::__Cr_ctor_usize_1bd8b(ret, (*decoder).base.utf16_length() as usize);
    let _utf16 = rt::guard(ret);
    Utf8DecoderBase::<Utf8Decoder>::Decode_u16_ptr::<{ DecoderTraits_Utf8Decoder::kAllowIncompleteSequences }>(
        decoder as *mut Utf8DecoderBase<Utf8Decoder>,
        vector_u16::op_index(ret, 0),
        utf8_data,
    );
    core::mem::forget(_utf16);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest {
    pub base: TestWithIsolateAndZone,
    pub save_flags_: SaveFlags,
    pub state_: UnoptimizedCompileState,
    pub reusable_state_: ReusableUnoptimizedCompileState,
    pub parse_info_: ParseInfo,
    pub local_isolate_: *mut LocalIsolate,
    pub source_string_: Handle<String_>,
    pub script_: Handle<Script>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest),
    pub delete: unsafe fn(*mut LocalFactoryTest),
    pub SetUp: unsafe fn(*mut LocalFactoryTest),
    pub TearDown: unsafe fn(*mut LocalFactoryTest),
    pub TestBody: unsafe fn(*mut LocalFactoryTest),
    pub Setup: unsafe fn(*mut LocalFactoryTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_VTABLE: rt::Const<(rt::VTable<LocalFactoryTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_vtable {
        destroy: LocalFactoryTest::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const LocalFactoryTest_VTABLE.0.0.slots as *const rt::Table;
        ParseInfo::dtor(&raw mut (*this).parse_info_);
        ReusableUnoptimizedCompileState::dtor(&raw mut (*this).reusable_state_);
        UnoptimizedCompileState::dtor(&raw mut (*this).state_);
        SaveFlags::dtor(&raw mut (*this).save_flags_);
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const LocalFactoryTest_VTABLE.0.0.slots as *const rt::Table;
        SaveFlags::ctor(&raw mut (*this).save_flags_);
        (*this).state_ = UnoptimizedCompileState::new();
        ReusableUnoptimizedCompileState::ctor(
            &raw mut (*this).reusable_state_,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        ParseInfo::ctor(
            &raw mut (*this).parse_info_,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            UnoptimizedCompileFlags::ForToplevelCompile(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                true,
                construct_language_mode((*v8_flags.p()).use_strict.to_bool()),
                repl_mode::kNo,
                script_type::kClassic,
                (*v8_flags.p()).lazy.to_bool(),
            ),
            &raw mut (*this).state_,
            &raw mut (*this).reusable_state_,
        );
        (*this).local_isolate_ = Isolate::main_thread_local_isolate(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        ));
        (*this).source_string_ = Handle::<String_>::new();
        (*this).script_ = Handle::<Script>::new();
    }

    #[inline]
    pub unsafe fn ParseProgram(this: *mut Self, source: *const i8) -> *mut FunctionLiteral {
        rt::local!(utf16_source, vector_u16);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), source, rt::zeroed!(allocator<i8>));
            DecodeUtf8(utf16_source, t_1.live());
        }
        let _utf16_source = rt::guard(utf16_source);
        // Normally this would be an external string or whatever, we don't have to
        // worry about it for now.
        (*this).source_string_ = Factory::NewStringFromUtf8(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(source),
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        (*this).script_ = ParseInfo::CreateScript_LocalIsolate(
            &raw mut (*this).parse_info_,
            Self::local_isolate(this),
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_empty_string_685d9(
                    Self::local_factory(this) as *mut FactoryBase<LocalFactory>
                ),
            ),
            MaybeDirectHandle::<FixedArray>::new_NullMaybeHandleType(kNullMaybeHandle),
            ScriptOriginOptions::new_bool(false, false, false, false),
            NOT_NATIVES_CODE,
        );
        ParseInfo::set_character_stream(
            &raw mut (*this).parse_info_,
            ScannerStream::ForTesting_u16_ptr(vector_u16::data(utf16_source), vector_u16::size(utf16_source)),
        );
        rt::local!(parser, Parser);
        Parser::ctor(parser, Self::local_isolate(this), Self::parse_info(this));
        let _parser = rt::guard(parser);
        Parser::InitializeEmptyScopeChain(parser, Self::parse_info(this));
        Parser::ParseOnBackground(
            parser,
            Self::local_isolate(this),
            Self::parse_info(this),
            DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_),
            0,
            0,
            kFunctionLiteralIdTopLevel,
        );
        DeclarationScope::AllocateScopeInfos_LocalIsolate(
            Self::parse_info(this),
            DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_),
            Self::local_isolate(this),
        );
        // Create the SFI list on the script so that SFI SetScript works.
        let infos = DirectHandle::<WeakFixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewWeakFixedArray_u32_AllocationType_653de(
                Self::local_factory(this) as *mut FactoryBase<LocalFactory>,
                ParseInfo::max_info_id(Self::parse_info(this)).wrapping_add(1) as u32,
                allocation_type::kOld,
            ),
        );
        Script::set_infos(
            (*this).script_.internal_op_arrow_const_e867b().op_arrow(),
            infos.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        ParseInfo::literal(Self::parse_info(this))
    }

    #[inline]
    pub unsafe fn parse_info(this: *mut Self) -> *mut ParseInfo { &raw mut (*this).parse_info_ }

    #[inline]
    pub unsafe fn script(this: *mut Self) -> DirectHandle<Script> {
        DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_)
    }

    #[inline]
    pub unsafe fn local_isolate(this: *mut Self) -> *mut LocalIsolate { (*this).local_isolate_ }

    #[inline]
    pub unsafe fn local_factory(this: *mut Self) -> *mut LocalFactory {
        LocalIsolate::factory(Self::local_isolate(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test),
    pub Setup: unsafe fn(
        *mut LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_vtable {
        destroy: LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let string_vector = StaticOneByteVector::<4>(c"foo".as_ptr() as *const [i8; 4]);
        let string: DirectHandle<String_> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            let local_string = Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_InternalizeString_Vector_const_u8_95af7(
                    LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>,
                    string_vector,
                ),
            );
            DirectHandle::<String_>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<
                String_,
            >(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                local_string,
            ))
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"foo".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string->IsOneByteEqualTo(\"foo\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    string.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let same_string = FactoryBase::<Factory>::internal_NewStringFromOneByte_Vector_const_u8_AllocationType_8cc15(
            Isolate::factory(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ) as *mut FactoryBase<Factory>,
            string_vector,
            allocation_type::kYoung,
        )
        .ToHandleChecked();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_25aff::<String_>(
                &raw mut gtest_ar,
                c"*string".as_ptr(),
                c"*same_string".as_ptr(),
                &string.internal_op_deref_const_6bcd5(),
                &same_string.internal_op_deref_const_a21ff(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    same_string.internal_op_deref_const_a21ff().base,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*same_string)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        let internalized_string =
            DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeString_String_(
                Isolate::factory(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                        WithDefaultPlatformMixin<Test>,
                        0,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                ),
                same_string,
            ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<String_, String_>(
                &raw mut gtest_ar,
                c"*string".as_ptr(),
                c"*internalized_string".as_ptr(),
                &string.internal_op_deref_const_6bcd5(),
                &internalized_string.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_test_info_() {
    *LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1745);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneByteInternalizedString_IsAddedToStringTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_1745::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test>,
                >(TestFactoryImpl::<
                    LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test,
                >::internal_new_8a3fd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_OneByteInternalizedString_IsAddedToStringTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test),
    pub Setup: unsafe fn(
        *mut LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_vtable {
        destroy: LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let string_vector = StaticOneByteVector::<4>(c"foo".as_ptr() as *const [i8; 4]);
        let string_1: DirectHandle<String_>;
        let string_2: DirectHandle<String_>;
        {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            let local_string_1 = Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_InternalizeString_Vector_const_u8_95af7(
                    LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>,
                    string_vector,
                ),
            );
            let local_string_2 = Handle::<String_>::new_T_172::<InternalizedString>(
                FactoryBase::<LocalFactory>::internal_InternalizeString_Vector_const_u8_95af7(
                    LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>,
                    string_vector,
                ),
            );
            string_1 = DirectHandle::<String_>::internal_new_T_674_f08ef(
                LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<String_>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    local_string_1,
                ),
            );
            string_2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
                LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<String_>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    local_string_2,
                ),
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    string_1.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"foo".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string_1->IsOneByteEqualTo(\"foo\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    string_1.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*string_1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<String_, String_>(
                &raw mut gtest_ar,
                c"*string_1".as_ptr(),
                c"*string_2".as_ptr(),
                &string_1.internal_op_deref_const_6bcd5(),
                &string_2.internal_op_deref_const_6bcd5(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_test_info_() {
    *LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a3b6);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OneByteInternalizedString_DuplicateIsDeduplicated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                143,
            ),
            unique_ptr_a3b6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test>,
                >(TestFactoryImpl::<
                    LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test,
                >::internal_new_95cbd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_OneByteInternalizedString_DuplicateIsDeduplicated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_AstRawString_IsInternalized_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_AstRawString_IsInternalized_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_AstRawString_IsInternalized_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_AstRawString_IsInternalized_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_AstRawString_IsInternalized_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_AstRawString_IsInternalized_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_AstRawString_IsInternalized_Test),
    pub Setup:
        unsafe fn(*mut LocalFactoryTest_AstRawString_IsInternalized_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_AstRawString_IsInternalized_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_AstRawString_IsInternalized_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_AstRawString_IsInternalized_Test_vtable {
        destroy: LocalFactoryTest_AstRawString_IsInternalized_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_AstRawString_IsInternalized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_AstRawString_IsInternalized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_AstRawString_IsInternalized_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_AstRawString_IsInternalized_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(ast_value_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_value_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_value_factory = rt::guard(ast_value_factory);
        let raw_string = AstValueFactory::GetOneByteString(ast_value_factory, c"foo".as_ptr());
        let string: DirectHandle<String_> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            AstValueFactory::Internalize_LocalIsolate(
                ast_value_factory,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<InternalizedString>(
                    LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                    AstRawString::string(raw_string),
                ),
            )
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"foo".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string->IsOneByteEqualTo(\"foo\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsInternalizedString_Tagged_HeapObject(
                    string.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsInternalizedString(*string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LocalFactoryTest_AstRawString_IsInternalized_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_AstRawString_IsInternalized_Test_test_info_() {
    *LocalFactoryTest_AstRawString_IsInternalized_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_86ae_286ae);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AstRawString_IsInternalized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                165,
            ),
            __Cr_unique_ptr_86ae_286ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_AstRawString_IsInternalized_Test>>(
                    TestFactoryImpl::<LocalFactoryTest_AstRawString_IsInternalized_Test>::internal_new_7b243(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_AstRawString_IsInternalized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_AstConsString_CreatesConsString_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_AstConsString_CreatesConsString_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_AstConsString_CreatesConsString_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_AstConsString_CreatesConsString_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_AstConsString_CreatesConsString_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_AstConsString_CreatesConsString_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_AstConsString_CreatesConsString_Test),
    pub Setup: unsafe fn(
        *mut LocalFactoryTest_AstConsString_CreatesConsString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_AstConsString_CreatesConsString_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_AstConsString_CreatesConsString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_AstConsString_CreatesConsString_Test_vtable {
        destroy: LocalFactoryTest_AstConsString_CreatesConsString_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_AstConsString_CreatesConsString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_AstConsString_CreatesConsString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_AstConsString_CreatesConsString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_AstConsString_CreatesConsString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(ast_value_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_value_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_value_factory = rt::guard(ast_value_factory);
        let string: DirectHandle<String_> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            let foo_string = AstValueFactory::GetOneByteString(ast_value_factory, c"foo".as_ptr());
            let bar_string =
                AstValueFactory::GetOneByteString(ast_value_factory, c"bar-plus-padding-for-length".as_ptr());
            let foobar_string = AstValueFactory::NewConsString_AstRawString_ptr_AstRawString_ptr(
                ast_value_factory,
                foo_string,
                bar_string,
            );
            AstValueFactory::Internalize_LocalIsolate(
                ast_value_factory,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            DirectHandle::<String_>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<
                String_,
            >(
                LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                AstConsString::GetString_LocalIsolate(
                    foobar_string,
                    LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
                ),
            ))
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsConsString(
                    string.internal_op_deref_const_6bcd5().base,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsConsString(*string)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::Equals(
                    string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Factory::NewStringFromStaticChars::<31>(
                        Isolate::factory(WithInternalIsolateMixin::<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        )),
                        c"foobar-plus-padding-for-length".as_ptr() as *const [i8; 31],
                        allocation_type::kYoung,
                    )
                    .internal_op_deref_const_a21ff(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"string->Equals(*isolate()->factory()->NewStringFromStaticChars( \"foobar-plus-padding-for-length\"))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LocalFactoryTest_AstConsString_CreatesConsString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_AstConsString_CreatesConsString_Test_test_info_() {
    *LocalFactoryTest_AstConsString_CreatesConsString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2124);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AstConsString_CreatesConsString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_2124::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_AstConsString_CreatesConsString_Test>>(
                    TestFactoryImpl::<LocalFactoryTest_AstConsString_CreatesConsString_Test>::internal_new_3ecd1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_AstConsString_CreatesConsString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_EmptyScript_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_EmptyScript_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_EmptyScript_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_EmptyScript_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_EmptyScript_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_EmptyScript_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_EmptyScript_Test),
    pub Setup: unsafe fn(*mut LocalFactoryTest_EmptyScript_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_EmptyScript_Test_VTABLE: rt::Const<
    (rt::VTable<LocalFactoryTest_EmptyScript_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_EmptyScript_Test_vtable {
        destroy: LocalFactoryTest_EmptyScript_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_EmptyScript_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_EmptyScript_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_EmptyScript_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_EmptyScript_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let program = LocalFactoryTest::ParseProgram(this as *mut LocalFactoryTest, rt::EMPTY.as_ptr());
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<SharedFunctionInfo>(LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)), FactoryBase::<LocalFactory>::internal_NewSharedFunctionInfoForLiteral_FunctionLiteral_ptr_DirectHandle_Script_bool_831e4(LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>, program, LocalFactoryTest::script(this as *mut LocalFactoryTest), true)))
        };
        let root_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"root_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"0".as_ptr(),
                &SharedFunctionInfo::function_literal_id(
                    root_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kRelaxedLoad,
                ),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static LocalFactoryTest_EmptyScript_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_EmptyScript_Test_test_info_() {
    *LocalFactoryTest_EmptyScript_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7fb4);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyScript".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                209,
            ),
            unique_ptr_7fb4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_EmptyScript_Test>>(TestFactoryImpl::<
                    LocalFactoryTest_EmptyScript_Test,
                >::internal_new_b57eb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_EmptyScript_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_LazyFunction_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_LazyFunction_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_LazyFunction_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_LazyFunction_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_LazyFunction_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_LazyFunction_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_LazyFunction_Test),
    pub Setup: unsafe fn(*mut LocalFactoryTest_LazyFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_LazyFunction_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_LazyFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_LazyFunction_Test_vtable {
        destroy: LocalFactoryTest_LazyFunction_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_LazyFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_LazyFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_LazyFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_LazyFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let program = LocalFactoryTest::ParseProgram(this as *mut LocalFactoryTest, c"function lazy() {}".as_ptr());
        let lazy = FunctionDeclaration::fun(AstNode::AsFunctionDeclaration(
            ThreadedListBase_Declaration_EmptyBase::base_AtForTest_i32_aee61(
                Scope::declarations(FunctionLiteral::scope(program) as *mut Scope),
                0,
            ) as *mut AstNode,
        ));
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<SharedFunctionInfo>(LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)), FactoryBase::<LocalFactory>::internal_NewSharedFunctionInfoForLiteral_FunctionLiteral_ptr_DirectHandle_Script_bool_831e4(LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>, lazy, LocalFactoryTest::script(this as *mut LocalFactoryTest), true)))
        };
        let lazy_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"lazy_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(
                    lazy_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kRelaxedLoad,
                ),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    SharedFunctionInfo::Name(lazy_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"lazy".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_sfi->Name()->IsOneByteEqualTo(\"lazy\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::is_compiled(
                    lazy_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        244,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_sfi->is_compiled()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SharedFunctionInfo::HasUncompiledDataWithoutPreparseData(
                        lazy_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_LocalIsolate(LocalFactoryTest::local_isolate(
                            this as *mut LocalFactoryTest,
                        )),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, string);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        245,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lazy_sfi->HasUncompiledDataWithoutPreparseData(local_isolate())".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
    }
}

pub static LocalFactoryTest_LazyFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_LazyFunction_Test_test_info_() {
    *LocalFactoryTest_LazyFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5857);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LazyFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                225,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                225,
            ),
            unique_ptr_5857::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_LazyFunction_Test>>(TestFactoryImpl::<
                    LocalFactoryTest_LazyFunction_Test,
                >::internal_new_79835(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_LazyFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_EagerFunction_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_EagerFunction_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_EagerFunction_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_EagerFunction_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_EagerFunction_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_EagerFunction_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_EagerFunction_Test),
    pub Setup: unsafe fn(*mut LocalFactoryTest_EagerFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_EagerFunction_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_EagerFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_EagerFunction_Test_vtable {
        destroy: LocalFactoryTest_EagerFunction_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_EagerFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_EagerFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_EagerFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_EagerFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let program = LocalFactoryTest::ParseProgram(this as *mut LocalFactoryTest, c"(function eager() {})".as_ptr());
        // Rewritten to `.result = (function eager() {}); return .result`
        let eager = AstNode::AsFunctionLiteral(Assignment::value(AstNode::AsAssignment(
            (*AstNode::AsExpressionStatement(
                *ZoneList::<*mut Statement>::at(FunctionLiteral::body(program), 0) as *mut AstNode
            ))
            .expression() as *mut AstNode,
        )) as *mut AstNode);
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<SharedFunctionInfo>(LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)), FactoryBase::<LocalFactory>::internal_NewSharedFunctionInfoForLiteral_FunctionLiteral_ptr_DirectHandle_Script_bool_831e4(LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>, eager, LocalFactoryTest::script(this as *mut LocalFactoryTest), true)))
        };
        let eager_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"eager_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(
                    eager_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kRelaxedLoad,
                ),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    SharedFunctionInfo::Name(eager_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"eager".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        270,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eager_sfi->Name()->IsOneByteEqualTo(\"eager\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SharedFunctionInfo::HasUncompiledData(
                    eager_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_LocalIsolate(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, string);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        271,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"eager_sfi->HasUncompiledData(local_isolate())".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        // TODO(leszeks): Add compilation support and enable these checks.
        // EXPECT_TRUE(eager_sfi->is_compiled());
        // EXPECT_TRUE(eager_sfi->HasBytecodeArray());
    }
}

pub static LocalFactoryTest_EagerFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_EagerFunction_Test_test_info_() {
    *LocalFactoryTest_EagerFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_036e);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EagerFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_036e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_EagerFunction_Test>>(TestFactoryImpl::<
                        LocalFactoryTest_EagerFunction_Test,
                    >::internal_new_90909(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_EagerFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_ImplicitNameFunction_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_ImplicitNameFunction_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_ImplicitNameFunction_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_ImplicitNameFunction_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_ImplicitNameFunction_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_ImplicitNameFunction_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_ImplicitNameFunction_Test),
    pub Setup: unsafe fn(*mut LocalFactoryTest_ImplicitNameFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_ImplicitNameFunction_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_ImplicitNameFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_ImplicitNameFunction_Test_vtable {
        destroy: LocalFactoryTest_ImplicitNameFunction_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_ImplicitNameFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_ImplicitNameFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_ImplicitNameFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_ImplicitNameFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let program = LocalFactoryTest::ParseProgram(
            this as *mut LocalFactoryTest,
            c"let implicit_name = function() {}".as_ptr(),
        );
        let implicit_name = AstNode::AsFunctionLiteral(Assignment::value(AstNode::AsAssignment(
            (*AstNode::AsExpressionStatement(*ZoneList::<*mut Statement>::at(
                Block::statements(AstNode::AsBlock(
                    *ZoneList::<*mut Statement>::at(FunctionLiteral::body(program), 0) as *mut AstNode
                )),
                0,
            ) as *mut AstNode))
            .expression() as *mut AstNode,
        )) as *mut AstNode);
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<SharedFunctionInfo>(LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)), FactoryBase::<LocalFactory>::internal_NewSharedFunctionInfoForLiteral_FunctionLiteral_ptr_DirectHandle_Script_bool_831e4(LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>, implicit_name, LocalFactoryTest::script(this as *mut LocalFactoryTest), true)))
        };
        let implicit_name_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"implicit_name_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(
                    implicit_name_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kRelaxedLoad,
                ),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    SharedFunctionInfo::Name(implicit_name_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"implicit_name".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        301,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"implicit_name_sfi->Name()->IsOneByteEqualTo(\"implicit_name\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static LocalFactoryTest_ImplicitNameFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_ImplicitNameFunction_Test_test_info_() {
    *LocalFactoryTest_ImplicitNameFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ce8);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImplicitNameFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                277,
            ),
            unique_ptr_3ce8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_ImplicitNameFunction_Test>>(
                    TestFactoryImpl::<LocalFactoryTest_ImplicitNameFunction_Test>::internal_new_96340(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_ImplicitNameFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_GCDuringPublish_Test {
    pub base: LocalFactoryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalFactoryTest_GCDuringPublish_Test_vtable {
    pub destroy: unsafe fn(*mut LocalFactoryTest_GCDuringPublish_Test),
    pub delete: unsafe fn(*mut LocalFactoryTest_GCDuringPublish_Test),
    pub SetUp: unsafe fn(*mut LocalFactoryTest_GCDuringPublish_Test),
    pub TearDown: unsafe fn(*mut LocalFactoryTest_GCDuringPublish_Test),
    pub TestBody: unsafe fn(*mut LocalFactoryTest_GCDuringPublish_Test),
    pub Setup: unsafe fn(*mut LocalFactoryTest_GCDuringPublish_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalFactoryTest_GCDuringPublish_Test_VTABLE: rt::Const<(
    rt::VTable<LocalFactoryTest_GCDuringPublish_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalFactoryTest_GCDuringPublish_Test_vtable {
        destroy: LocalFactoryTest_GCDuringPublish_Test::dtor,
        delete: |p0| unsafe {
            LocalFactoryTest_GCDuringPublish_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalFactoryTest_GCDuringPublish_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalFactoryTest_GCDuringPublish_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LocalFactoryTest::ctor(this as *mut LocalFactoryTest);
        *(this as *mut *const rt::Table) =
            &raw const LocalFactoryTest_GCDuringPublish_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let program = LocalFactoryTest::ParseProgram(
            this as *mut LocalFactoryTest,
            c"let implicit_name = function() {}".as_ptr(),
        );
        let implicit_name = AstNode::AsFunctionLiteral(Assignment::value(AstNode::AsAssignment(
            (*AstNode::AsExpressionStatement(*ZoneList::<*mut Statement>::at(
                Block::statements(AstNode::AsBlock(
                    *ZoneList::<*mut Statement>::at(FunctionLiteral::body(program), 0) as *mut AstNode
                )),
                0,
            ) as *mut AstNode))
            .expression() as *mut AstNode,
        )) as *mut AstNode);
        let shared: DirectHandle<SharedFunctionInfo> = {
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(
                handle_scope,
                LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest),
            );
            let _handle_scope = rt::guard(handle_scope);
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(LocalHeap::internal_NewPersistentHandle_T_99_c82a9::<SharedFunctionInfo>(LocalIsolate::heap(LocalFactoryTest::local_isolate(this as *mut LocalFactoryTest)), FactoryBase::<LocalFactory>::internal_NewSharedFunctionInfoForLiteral_FunctionLiteral_ptr_DirectHandle_Script_bool_831e4(LocalFactoryTest::local_factory(this as *mut LocalFactoryTest) as *mut FactoryBase<LocalFactory>, implicit_name, LocalFactoryTest::script(this as *mut LocalFactoryTest), true)))
        };
        let implicit_name_sfi = shared;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"implicit_name_sfi->function_literal_id(kRelaxedLoad)".as_ptr(),
                c"1".as_ptr(),
                &SharedFunctionInfo::function_literal_id(
                    implicit_name_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    kRelaxedLoad,
                ),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(String_::IsOneByteEqualTo(
                    SharedFunctionInfo::Name(implicit_name_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"implicit_name".as_ptr(),
                        __size_: 13,
                        _of: std::marker::PhantomData,
                    },
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        328,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"implicit_name_sfi->Name()->IsOneByteEqualTo(\"implicit_name\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static LocalFactoryTest_GCDuringPublish_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalFactoryTest_GCDuringPublish_Test_test_info_() {
    *LocalFactoryTest_GCDuringPublish_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31d9);
        string::ctor_0(t_1.p(), c"LocalFactoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GCDuringPublish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_LocalFactoryTest(),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<LocalFactoryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-factory-unittest.cc".as_ptr(),
                304,
            ),
            unique_ptr_31d9::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LocalFactoryTest_GCDuringPublish_Test>>(TestFactoryImpl::<
                        LocalFactoryTest_GCDuringPublish_Test,
                    >::internal_new_19bd8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalFactoryTest_GCDuringPublish_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LocalFactoryTest::dtor(this as *mut LocalFactoryTest); }
}
