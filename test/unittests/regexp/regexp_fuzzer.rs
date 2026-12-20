// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-fuzzer.cc

use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::Local;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{Construct, Delete, allocator};
use crate::lib::optional::{OptionalU16DictionaryEntry, OptionalU8DictionaryEntry};
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleFlagVariant, TupleI8Variant, TupleInRangeImpl, TupleOneOfImpl, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8,
};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::variant::{VariantI8TupleU16, VariantI8TupleU8};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::Object;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{Flag, flag};
use crate::test_::unittests::copies::lib::tuple::TupleI8;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::{
    bit_flag_combination_of, one_of_i8,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI8,
};
use crate::test_::unittests::regexp::regexp_grammar::in_pattern_grammar;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, container_of, container_of_vector, filter, in_range, just, just_vector, map, one_of_2,
    one_of_vector_element_of_impl, printable_ascii_char,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseArbitraryBytesClosureI8U16, ContainerOfImplBaseArbitraryBytesClosureI8U8,
    ContainerOfImplBaseArbitraryBytesClosureU16, ContainerOfImplBaseArbitraryBytesClosureU8, ContainerOfImplBaseU16,
    ContainerOfImplBaseU8, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseU16OneOfImpl, DomainBaseU8OneOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    Call, CallWithBits, MapImplFlag, MapImplI8, MapImplI8InRangeImpl, MapImplI8InRangeImpl_2, MapImplI8_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{OneOfImplU16, OneOfImplU8};
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseI8U16, DefaultRegistrationBaseI8U8, Registration, RegistrationDefaultRegistrationBase,
    RegistrationWithDomainsBase, get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTest<T> {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub i_isolate: *mut isolate::Isolate,
    pub factory: *mut Factory,
    pub base_instantiation_type: PerFuzzTestFixture,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RegExpTest<T> {
    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithContext>::construct_base(
            this as *mut GoogleTestFixtureAdapter<TestWithContext>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        (*this).context = TestWithContext::context(this as *const TestWithContext);
        (*this).isolate = TestWithIsolate::isolate(this as *const TestWithIsolate);
        (*this).i_isolate = (*this).isolate as *mut isolate::Isolate;
        (*this).factory = isolate::Isolate::factory((*this).i_isolate);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithContext>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<TestWithContext>,
            vtt.add(1),
        );
    }

    pub unsafe fn test(this: *mut Self, regexp: DirectHandle<JSRegExp>, subject: DirectHandle<String>) {
        rt::object!(try_catch = TryCatch::construct((*this).isolate));
        // Exceptions will be swallowed by the try/catch above.
        use_2!(Use::new::<MaybeDirectHandle<Object>>(&mut RegExp::exec_single(
            (*this).i_isolate,
            regexp,
            subject,
            0,
            RegExpMatchInfo::make((*this).i_isolate, 2, AllocationType::Young)
        )));
    }

    pub unsafe fn run_regexp<U: Copy>(
        this: *mut Self,
        regexp_input: *const string,
        flags: *const Flags<i32, i32, i32>,
        test_input: *const vector<T, allocator<T>>,
    ) where
        U: CreateString<T>,
    {
        check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
        if string::size(regexp_input) > 2147483647 {
            return;
        }
        // Convert input string.
        let maybe_source = MaybeDirectHandle::<String>::from_maybe_handle(Factory::new_string_from_utf8(
            (*this).factory,
            string::to_string_view(regexp_input),
            AllocationType::Young,
        ));
        let mut source = DirectHandle::<String>::new();
        if !maybe_source.to_handle(&raw mut source) {
            isolate::Isolate::clear_exception((*this).i_isolate);
            return;
        }
        // Create regexp.
        let mut regexp = DirectHandle::<JSRegExp>::new();
        {
            check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
            rt::object!(try_catch_inner = TryCatch::construct((*this).isolate));
            let maybe_regexp = JSRegExp::make(
                (*this).i_isolate,
                source,
                JSRegExp::as_js_regexp_flags(*flags),
                /* backtrack_limit */ 1000000,
            );
            if !maybe_regexp.to_handle(&raw mut regexp) {
                isolate::Isolate::clear_exception((*this).i_isolate);
                return;
            }
        }
        // Convert input bytes for the subject string.
        let subject = <U as CreateString<T>>::create_string(
            this as *mut U,
            ConstVector::<T>::with_data(
                vector::<T, allocator<T>>::data(test_input),
                vector::<T, allocator<T>>::size(test_input),
            ),
        );
        // Test the regexp on the subject, itself and an empty string.
        Self::test(this, regexp, DirectHandle::<String>::from_handle(subject));
        Self::test(this, regexp, source);
        Self::test(
            this,
            regexp,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                (*this).factory as *mut FactoryBase<Factory>,
            )),
        );
        Isolate::request_garbage_collection_for_testing((*this).isolate, GarbageCollectionType::FullGarbageCollection);
        check!(!isolate::Isolate::has_exception((*this).i_isolate), c"!i_isolate_->has_exception()");
    }
}

impl RegExpTest<u8> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_TEST_U8_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    pub unsafe fn run_regexp_by_pointer(
        this: *mut Self,
        regexp_input: *const string,
        flags: *const Flags<i32, i32, i32>,
        test_input: *const vector<u8, allocator<u8>>,
    ) {
        Self::run_regexp::<RegExpOneByteTest>(this, regexp_input, flags, test_input)
    }
}

impl RegExpTest<u16> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_TEST_U16_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    pub unsafe fn run_regexp_by_pointer_u16(
        this: *mut Self,
        regexp_input: *const string,
        flags: *const Flags<i32, i32, i32>,
        test_input: *const vector<u16, allocator<u16>>,
    ) {
        Self::run_regexp::<RegExpTwoByteTest>(this, regexp_input, flags, test_input)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestVtable<T> {
    pub destroy: unsafe fn(*mut RegExpTest<T>),
    pub delete: unsafe fn(*mut RegExpTest<T>),
    pub set_up: unsafe fn(*mut RegExpTest<T>),
    pub tear_down: unsafe fn(*mut RegExpTest<T>),
    pub test_body: unsafe fn(*mut RegExpTest<T>),
    pub setup: unsafe fn(*mut RegExpTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpTest<T>, ConstVector<T>) -> Handle<String>,
}

pub static REGEXP_TEST_U8_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTest<u8>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable::<u8> {
            destroy: RegExpTest::<u8>::destroy,
            delete: |p0| unsafe {
                RegExpTest::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTest<u8>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTest::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_instantiation_type)) as *mut RegExpTest<u8>
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_instantiation_type)) as *mut RegExpTest<u8>
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));

static REGEXP_TEST_U8_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));
pub static REGEXP_TEST_U8_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(REGEXP_TEST_U8_VTABLE),
    rt::table!(REGEXP_TEST_U8_VTT_TABLES),
    rt::table!(REGEXP_TEST_U8_VTT_TABLES, 1),
    rt::table!(REGEXP_TEST_U8_VTABLE, 1),
]);

pub static REGEXP_TEST_U16_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTest<u16>, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable::<u16> {
            destroy: RegExpTest::<u16>::destroy,
            delete: |p0| unsafe {
                RegExpTest::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
            -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTest<u16>, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTest::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_instantiation_type)) as *mut RegExpTest<u16>
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_instantiation_type)) as *mut RegExpTest<u16>
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));

static REGEXP_TEST_U16_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));
pub static REGEXP_TEST_U16_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(REGEXP_TEST_U16_VTABLE),
    rt::table!(REGEXP_TEST_U16_VTT_TABLES),
    rt::table!(REGEXP_TEST_U16_VTT_TABLES, 1),
    rt::table!(REGEXP_TEST_U16_VTABLE, 1),
]);

/// Domain over all combinations of regexp flags.
pub unsafe fn arbitrary_flags(ret: *mut Domain<Flags<i32, i32, i32>>) {
    // The unicode and unicode_sets bits are incompatible.
    rt::object!(
        BitFlagCombinationOfImpl,
        bits_supporting_unicode = bit_flag_combination_of(initializer_list::of(&[
            flag::HAS_INDICES,
            flag::GLOBAL,
            flag::IGNORE_CASE,
            flag::MULTILINE,
            flag::STICKY,
            flag::UNICODE,
            flag::DOT_ALL
        ]))
    );
    rt::object!(
        BitFlagCombinationOfImpl,
        bits_supporting_unicode_sets = bit_flag_combination_of(initializer_list::of(&[
            flag::HAS_INDICES,
            flag::GLOBAL,
            flag::IGNORE_CASE,
            flag::MULTILINE,
            flag::STICKY,
            flag::UNICODE_SETS,
            flag::DOT_ALL
        ]))
    );
    rt::object!(
        OneOfImplFlag,
        bits = one_of_2::<OneOfImplFlag, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>(
            &mut rt::scoped(BitFlagCombinationOfImpl::new_copy(bits_supporting_unicode)).0,
            &mut rt::scoped(BitFlagCombinationOfImpl::new_copy(bits_supporting_unicode_sets)).0
        )
    );
    rt::local!(flags, MapImplFlag);
    {
        rt::temp!(t, OneOfImplFlag);
        map::<
            ArbitraryFlagsClosure,
            OneOfImplFlag,
            Flags<i32, i32, i32>,
            TupleFlagVariant,
            TupleOneOfImpl<OneOfImplFlag>,
            vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>,
        >(flags, ArbitraryFlagsClosure { _empty: 0 }, {
            OneOfImplFlag::construct_copy(t.p(), bits);
            t.live()
        });
    }
    let _flags = rt::guard(flags);
    // Filter out any other incompatibilities.
    *ret = {
        rt::temp!(t, MapImplFlag);
        rt::temp!(t_2, FilterImpl<Flags<i32, i32, i32>>);
        filter::<Flags<i32, i32, i32>, ArbitraryFlagsClosure_2, MapImplFlag, TupleFlagVariant>(
            t_2.p(),
            ArbitraryFlagsClosure_2 { _empty: 0 },
            {
                MapImplFlag::construct_copy(t.p(), flags);
                t.live()
            },
        );
        Domain::<Flags<i32, i32, i32>>::new::<FilterImpl<Flags<i32, i32, i32>>, CopyableAny>(
            t_2.live() as *mut DomainBase<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>, CopyableAny>
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: Flag) -> Flags<i32, i32, i32> {
        Flags::<i32, i32, i32>::from_flag(bits)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure_2 {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, f: Flags<i32, i32, i32>) -> bool { RegExp::verify_flags(f) }
}

rt::forward!(ArbitraryFlagsClosure as CallWithBits<Flag, Flags<i32, i32, i32>>: call(this: *const Self, bits: Flag) -> Flags<i32, i32, i32> = Self::call);
rt::forward!(ArbitraryFlagsClosure_2 as CallWithSeed<Flags<i32, i32, i32>, bool, 0, 0>: call(this: *const Self, f: Flags<i32, i32, i32>) -> bool = Self::call);

/// Domain over bytes for a test string to test regular expressions on.
/// The resulting strings will consist of a fixed example, simple strings
/// of just a, b and space, strings with printable ascii characters and
/// strings with arbitrary characters.
pub unsafe fn arbitrary_bytes_u8(
    ret: *mut Domain<vector<u8, allocator<u8>>>,
    example: *const vector<u8, allocator<u8>>,
) {
    let signed_to_unsigned = ArbitraryBytesClosure::<u8> { _empty: 0, _of: std::marker::PhantomData };
    rt::object!(
        ElementOfImpl<vector<u8, allocator<u8>>>,
        just_example = just_vector::<u8>(&mut rt::scoped(vector::<u8, allocator<u8>>::new_copy_vector(example)).0)
    );
    rt::local!(simple_char, MapImplI8InRangeImpl);
    {
        rt::temp!(t, InRangeImpl<i8>);
        rt::temp!(t_2, ElementOfImpl<i8>);
        rt::temp!(t_3, OneOfImplI8);
        one_of_i8(
            t_3.p(),
            {
                in_range::<i8>(t.p(), b'a' as i8, b'b' as i8);
                t.live()
            },
            {
                just::<i8>(t_2.p(), b' ' as i8);
                t_2.live()
            },
        );
        map::<
            ArbitraryBytesClosure<u8>,
            OneOfImplI8,
            u8,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<u8, allocator<u8>>,
        >(simple_char, signed_to_unsigned, t_3.live());
    }
    let _simple_char = rt::guard(simple_char);
    rt::local!(simple_chars, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl);
    {
        rt::temp!(t, MapImplI8InRangeImpl);
        rt::temp!(t_2, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl);
        container_of::<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, MapImplI8InRangeImpl>(t_2.p(), {
            MapImplI8InRangeImpl::construct_copy(t.p(), simple_char);
            t.live()
        });
        SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl::construct_copy(
            simple_chars,
            ContainerOfImplBaseArbitraryBytesClosureI8U8::with_max_size(
                t_2.live() as *mut ContainerOfImplBaseArbitraryBytesClosureI8U8,
                10,
            ),
        );
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(printable_char, MapImplI8);
    {
        rt::temp!(t, InRangeImpl<i8>);
        printable_ascii_char(t.p());
        map::<
            ArbitraryBytesClosure<u8>,
            InRangeImpl<i8>,
            u8,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<u8, allocator<u8>>,
        >(printable_char, signed_to_unsigned, t.live());
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(printable_chars, SequenceContainerOfImplArbitraryBytesClosureU8);
    {
        rt::temp!(t, MapImplI8);
        rt::temp!(t_2, SequenceContainerOfImplArbitraryBytesClosureU8);
        container_of::<SequenceContainerOfImplArbitraryBytesClosureU8, MapImplI8>(t_2.p(), {
            MapImplI8::construct_copy_map_impl(t.p(), printable_char);
            t.live()
        });
        SequenceContainerOfImplArbitraryBytesClosureU8::construct_copy(
            printable_chars,
            ContainerOfImplBaseArbitraryBytesClosureU8::with_max_size(
                t_2.live() as *mut ContainerOfImplBaseArbitraryBytesClosureU8,
                10,
            ),
        );
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(arbitrary_chars, SequenceContainerOfImplU8);
    {
        rt::temp!(t, ArbitraryImpl<u8>);
        rt::temp!(t_2, SequenceContainerOfImplU8);
        container_of_vector::<
            u8,
            ArbitraryImpl<u8>,
            vector<u8, allocator<u8>>,
            ContainerDictionary<vector<u8, allocator<u8>>>,
            OptionalU8DictionaryEntry,
        >(t_2.p(), {
            arbitrary::<u8>(t.p());
            t.live()
        });
        SequenceContainerOfImplU8::construct_copy(
            arbitrary_chars,
            ContainerOfImplBaseU8::with_max_size(t_2.live() as *mut ContainerOfImplBaseU8, 10),
        );
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret = {
        rt::temp!(t, ElementOfImpl<vector<u8, allocator<u8>>>);
        rt::temp!(t_2, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl);
        rt::temp!(t_3, SequenceContainerOfImplArbitraryBytesClosureU8);
        rt::temp!(t_4, SequenceContainerOfImplU8);
        rt::temp!(t_5, OneOfImplU8);
        one_of_vector_element_of_impl::<u8>(
            t_5.p(),
            {
                *t.p() = <ElementOfImpl<vector<u8, allocator<u8>>>>::new_copy_u8(just_example);
                t.live()
            },
            {
                SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl::construct_copy(t_2.p(), simple_chars);
                t_2.live()
            },
            {
                SequenceContainerOfImplArbitraryBytesClosureU8::construct_copy(t_3.p(), printable_chars);
                t_3.live()
            },
            {
                SequenceContainerOfImplU8::construct_copy(t_4.p(), arbitrary_chars);
                t_4.live()
            },
        );
        Domain::<vector<u8, allocator<u8>>>::new::<OneOfImplU8, VariantI8TupleU8>(
            t_5.live() as *mut DomainBaseU8OneOfImpl
        )
    };
}

pub unsafe fn arbitrary_bytes_u16(
    ret: *mut Domain<vector<u16, allocator<u16>>>,
    example: *const vector<u16, allocator<u16>>,
) {
    let signed_to_unsigned = ArbitraryBytesClosure::<u16> { _empty: 0, _of: std::marker::PhantomData };
    rt::object!(
        ElementOfImpl<vector<u16, allocator<u16>>>,
        just_example = just_vector::<u16>(&mut rt::scoped(vector::<u16, allocator<u16>>::new_copy(example)).0)
    );
    rt::local!(simple_char, MapImplI8InRangeImpl_2);
    {
        rt::temp!(t, InRangeImpl<i8>);
        rt::temp!(t_2, ElementOfImpl<i8>);
        rt::temp!(t_3, OneOfImplI8);
        one_of_i8(
            t_3.p(),
            {
                in_range::<i8>(t.p(), b'a' as i8, b'b' as i8);
                t.live()
            },
            {
                just::<i8>(t_2.p(), b' ' as i8);
                t_2.live()
            },
        );
        map::<
            ArbitraryBytesClosure<u16>,
            OneOfImplI8,
            u16,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<u16, allocator<u16>>,
        >(simple_char, signed_to_unsigned, t_3.live());
    }
    let _simple_char = rt::guard(simple_char);
    rt::local!(simple_chars, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl);
    {
        rt::temp!(t, MapImplI8InRangeImpl_2);
        rt::temp!(t_2, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl);
        container_of::<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, MapImplI8InRangeImpl_2>(t_2.p(), {
            MapImplI8InRangeImpl_2::construct_copy(t.p(), simple_char);
            t.live()
        });
        SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl::construct_copy(
            simple_chars,
            ContainerOfImplBaseArbitraryBytesClosureI8U16::with_max_size(
                t_2.live() as *mut ContainerOfImplBaseArbitraryBytesClosureI8U16,
                10,
            ),
        );
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(printable_char, MapImplI8_2);
    {
        rt::temp!(t, InRangeImpl<i8>);
        printable_ascii_char(t.p());
        map::<
            ArbitraryBytesClosure<u16>,
            InRangeImpl<i8>,
            u16,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<u16, allocator<u16>>,
        >(printable_char, signed_to_unsigned, t.live());
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(printable_chars, SequenceContainerOfImplArbitraryBytesClosureU16);
    {
        rt::temp!(t, MapImplI8_2);
        rt::temp!(t_2, SequenceContainerOfImplArbitraryBytesClosureU16);
        container_of::<SequenceContainerOfImplArbitraryBytesClosureU16, MapImplI8_2>(t_2.p(), {
            MapImplI8_2::construct_copy_map_impl(t.p(), printable_char);
            t.live()
        });
        SequenceContainerOfImplArbitraryBytesClosureU16::construct_copy(
            printable_chars,
            ContainerOfImplBaseArbitraryBytesClosureU16::with_max_size(
                t_2.live() as *mut ContainerOfImplBaseArbitraryBytesClosureU16,
                10,
            ),
        );
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(arbitrary_chars, SequenceContainerOfImplU16);
    {
        rt::temp!(t, ArbitraryImpl<u16>);
        rt::temp!(t_2, SequenceContainerOfImplU16);
        container_of_vector::<
            u16,
            ArbitraryImpl<u16>,
            vector<u16, allocator<u16>>,
            ContainerDictionary<vector<u16, allocator<u16>>>,
            OptionalU16DictionaryEntry,
        >(t_2.p(), {
            arbitrary::<u16>(t.p());
            t.live()
        });
        SequenceContainerOfImplU16::construct_copy_u16(
            arbitrary_chars,
            ContainerOfImplBaseU16::with_max_size(t_2.live() as *mut ContainerOfImplBaseU16, 10),
        );
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret = {
        rt::temp!(t, ElementOfImpl<vector<u16, allocator<u16>>>);
        rt::temp!(t_2, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl);
        rt::temp!(t_3, SequenceContainerOfImplArbitraryBytesClosureU16);
        rt::temp!(t_4, SequenceContainerOfImplU16);
        rt::temp!(t_5, OneOfImplU16);
        one_of_vector_element_of_impl::<u16>(
            t_5.p(),
            {
                *t.p() = <ElementOfImpl<vector<u16, allocator<u16>>>>::new_copy_u16(just_example);
                t.live()
            },
            {
                SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl::construct_copy(t_2.p(), simple_chars);
                t_2.live()
            },
            {
                SequenceContainerOfImplArbitraryBytesClosureU16::construct_copy(t_3.p(), printable_chars);
                t_3.live()
            },
            {
                SequenceContainerOfImplU16::construct_copy_u16(t_4.p(), arbitrary_chars);
                t_4.live()
            },
        );
        Domain::<vector<u16, allocator<u16>>>::new::<OneOfImplU16, VariantI8TupleU16>(
            t_5.live() as *mut DomainBaseU16OneOfImpl
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBytesClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl ArbitraryBytesClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, cr: i8) -> u8 { cr as u8 }
}

impl ArbitraryBytesClosure<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, cr: i8) -> u16 { cr as u16 }
}

rt::forward!(ArbitraryBytesClosure<u8> as Call<i8, u8>: call(this: *const Self, cr: i8) -> u8 = ArbitraryBytesClosure::<u8>::call);
rt::forward!(ArbitraryBytesClosure<u16> as Call<i8, u16>: call(this: *const Self, cr: i8) -> u16 = ArbitraryBytesClosure::<u16>::call);

pub unsafe fn arbitrary_one_bytes(ret: *mut Domain<vector<u8, allocator<u8>>>) {
    arbitrary_bytes_u8(
        ret,
        &rt::scoped(vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(initializer_list::<u8>::of(
            &[b'f', b'o', b'o', b'b', b'a', b'r'],
        )))
        .0,
    );
}

pub unsafe fn arbitrary_two_bytes(ret: *mut Domain<vector<u16, allocator<u16>>>) {
    arbitrary_bytes_u16(
        ret,
        &rt::scoped(vector::<u16, allocator<u16>>::from_initializer_list(initializer_list::of(&[
            b'f' as u16,
            0xD83D,
            0xDCA9,
            b'b' as u16,
            b'a' as u16,
            0x2603,
        ])))
        .0,
    );
}

pub trait CreateString<T>: Sized {
    unsafe fn create_string(this: *mut Self, test_input: ConstVector<T>) -> Handle<String>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTest {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub i_isolate: *mut isolate::Isolate,
    pub factory: *mut Factory,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl RegExpOneByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, REGEXP_ONE_BYTE_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u8>::construct_base(this as *mut RegExpTest<u8>, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RegExpOneByteTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_ONE_BYTE_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u8>::destroy_base(this as *mut RegExpTest<u8>, vtt.add(1));
    }
}

rt::forward!(RegExpOneByteTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(RegExpOneByteTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RegExpOneByteTest {
    #[inline]
    pub unsafe fn create_string(this: *mut Self, test_input: ConstVector<u8>) -> Handle<String> {
        FactoryBase::<Factory>::new_string_from_one_byte(
            (*this).factory as *mut FactoryBase<Factory>,
            test_input,
            AllocationType::Young,
        )
        .to_handle_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpOneByteTestVtable {
    pub destroy: unsafe fn(*mut RegExpOneByteTest),
    pub delete: unsafe fn(*mut RegExpOneByteTest),
    pub set_up: unsafe fn(*mut RegExpOneByteTest),
    pub tear_down: unsafe fn(*mut RegExpOneByteTest),
    pub test_body: unsafe fn(*mut RegExpOneByteTest),
    pub setup: unsafe fn(*mut RegExpOneByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpOneByteTest, ConstVector<u8>) -> Handle<String>,
}

pub static REGEXP_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTableOf<RegExpOneByteTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpOneByteTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpOneByteTestVtable {
            destroy: RegExpOneByteTest::destroy,
            delete: |p0| unsafe {
                RegExpOneByteTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            create_string: RegExpOneByteTest::create_string,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpOneByteTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpOneByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                    as *mut RegExpOneByteTest)
            },
            delete: |p0| unsafe {
                RegExpOneByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_instantiation_type))
                    as *mut RegExpOneByteTest);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpOneByteTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));

static REGEXP_ONE_BYTE_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u8>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable::<u8> {
            destroy: RegExpTest::<u8>::destroy,
            delete: |p0| unsafe {
                RegExpTest::<u8>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTest::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_instantiation_type)) as *mut RegExpTest<u8>
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u8>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_instantiation_type)) as *mut RegExpTest<u8>
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u8>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));
pub static REGEXP_ONE_BYTE_TEST_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    rt::table!(REGEXP_ONE_BYTE_TEST_VTABLE),
    rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES),
    rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES, 2),
    rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES, 3),
    rt::table!(REGEXP_ONE_BYTE_TEST_VTT_TABLES, 1),
    rt::table!(REGEXP_ONE_BYTE_TEST_VTABLE, 1),
]);

rt::forward!(RegExpOneByteTest as CreateString<u8>: create_string(this: *mut Self, test_input: ConstVector<u8>) -> Handle<String> = Self::create_string);

pub static FUZZTEST_REG_REGEXP_ONE_BYTE_TEST_RUN_REGEXP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_regexp_one_byte_test_run_regexp() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<RegExpOneByteTest, rt::MemberFn, DefaultRegistrationBaseI8U8>);
        rt::temp!(t_3, InGrammarImpl);
        rt::temp!(t_4, Domain<Flags<i32, i32, i32>>);
        rt::temp!(t_5, Domain<vector<u8, allocator<u8>>>);
        rt::temp!(t_8, Registration<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>>);
        *RegistrationToken::assign::<
            RegExpOneByteTest,
            RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
            TupleStringBasicStringFlagsU8,
            unsafe fn(
                *mut TupleStringBasicStringFlagsU8,
                *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleStringBasicStringFlagsU8,
                *const TypedDomainConcept<TupleStringBasicStringFlagsU8>,
                *const CopyableAny,
            ),
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<u8, allocator<u8>>>,
            ASTNode,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<RegExpOneByteTest, rt::MemberFn, DefaultRegistrationBaseI8U8>::with_domains_move::<InGrammarImpl, ASTNode, unsafe fn(*mut TupleStringBasicStringFlagsU8, *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU8, *const TypedDomainConcept<TupleStringBasicStringFlagsU8>, *const CopyableAny)>(t_8.p(), {
                get_registration_with_fixture::<RegExpOneByteTest, DefaultRegistrationBaseI8U8>(t_2.p(), {
                    *t.p() = string::with_s(c"RegExpOneByteTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_s(c"RunRegExp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_s(c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                }, 162, rt::MemberFn::new(RegExpTest::<u8>::run_regexp_by_pointer as unsafe fn(*mut RegExpTest<u8>, *const string, *const Flags<i32, i32, i32>, *const vector<u8, allocator<u8>>)));
                t_2.live()
            }, {
                in_pattern_grammar(t_3.p());
                t_3.live()
            }, {
                arbitrary_flags(t_4.p());
                t_4.live()
            }, {
                arbitrary_one_bytes(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTest {
    pub base_fixture: TestWithContext,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub i_isolate: *mut isolate::Isolate,
    pub factory: *mut Factory,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl RegExpTwoByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, REGEXP_TWO_BYTE_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u16>::construct_base(this as *mut RegExpTest<u16>, vtt.add(1));
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RegExpTwoByteTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, REGEXP_TWO_BYTE_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        RegExpTest::<u16>::destroy_base(this as *mut RegExpTest<u16>, vtt.add(1));
    }
}

rt::forward!(RegExpTwoByteTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(RegExpTwoByteTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RegExpTwoByteTest {
    #[inline]
    pub unsafe fn create_string(this: *mut Self, test_input: ConstVector<u16>) -> Handle<String> {
        Factory::new_string_from_two_byte((*this).factory, test_input, AllocationType::Young).to_handle_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTwoByteTestVtable {
    pub destroy: unsafe fn(*mut RegExpTwoByteTest),
    pub delete: unsafe fn(*mut RegExpTwoByteTest),
    pub set_up: unsafe fn(*mut RegExpTwoByteTest),
    pub tear_down: unsafe fn(*mut RegExpTwoByteTest),
    pub test_body: unsafe fn(*mut RegExpTwoByteTest),
    pub setup: unsafe fn(*mut RegExpTwoByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub create_string: unsafe fn(*mut RegExpTwoByteTest, ConstVector<u16>) -> Handle<String>,
}

pub static REGEXP_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTableOf<RegExpTwoByteTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTwoByteTestVtable {
            destroy: RegExpTwoByteTest::destroy,
            delete: |p0| unsafe {
                RegExpTwoByteTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            create_string: RegExpTwoByteTest::create_string,
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
            -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(RegExpTwoByteTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTwoByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                    as *mut RegExpTwoByteTest)
            },
            delete: |p0| unsafe {
                RegExpTwoByteTest::destroy((p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_instantiation_type))
                    as *mut RegExpTwoByteTest);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTwoByteTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));

static REGEXP_TWO_BYTE_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<RegExpTestVtable<u16>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithContext>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegExpTestVtable::<u16> {
            destroy: RegExpTest::<u16>::destroy,
            delete: |p0| unsafe {
                RegExpTest::<u16>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::test_body(
                    p0 as *mut GoogleTestFixtureAdapter<TestWithContext>,
                )
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            create_string: |p0, p1| rt::pure_virtual(),
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                RegExpTest::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_instantiation_type)) as *mut RegExpTest<u16>
                )
            },
            delete: |p0| unsafe {
                RegExpTest::<u16>::destroy(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_instantiation_type)) as *mut RegExpTest<u16>
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(RegExpTest<u16>, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithContext> {
            destroy: GoogleTestFixtureAdapter::<TestWithContext>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithContext>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithContext>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithContext>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::destroy(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                );
                rt::operator_delete((p0 as *mut u8).sub(120) as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithContext>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithContext>
                )
            },
        },
    },
));
pub static REGEXP_TWO_BYTE_TEST_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    rt::table!(REGEXP_TWO_BYTE_TEST_VTABLE),
    rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES),
    rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES, 2),
    rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES, 3),
    rt::table!(REGEXP_TWO_BYTE_TEST_VTT_TABLES, 1),
    rt::table!(REGEXP_TWO_BYTE_TEST_VTABLE, 1),
]);

rt::forward!(RegExpTwoByteTest as CreateString<u16>: create_string(this: *mut Self, test_input: ConstVector<u16>) -> Handle<String> = Self::create_string);

pub static FUZZTEST_REG_REGEXP_TWO_BYTE_TEST_RUN_REGEXP: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_regexp_two_byte_test_run_regexp() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationDefaultRegistrationBase<RegExpTwoByteTest, rt::MemberFn, DefaultRegistrationBaseI8U16>);
        rt::temp!(t_3, InGrammarImpl);
        rt::temp!(t_4, Domain<Flags<i32, i32, i32>>);
        rt::temp!(t_5, Domain<vector<u16, allocator<u16>>>);
        rt::temp!(t_8, Registration<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>>);
        *RegistrationToken::assign::<
            RegExpTwoByteTest,
            RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
            TupleStringBasicStringFlagsU16,
            unsafe fn(
                *mut TupleStringBasicStringFlagsU16,
                *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>,
                BitGenRef,
            ),
            unsafe fn(
                *mut TupleStringBasicStringFlagsU16,
                *const TypedDomainConcept<TupleStringBasicStringFlagsU16>,
                *const CopyableAny,
            ),
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<u16, allocator<u16>>>,
            ASTNode,
            CopyableAny,
            CopyableAny,
            (),
            (),
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationDefaultRegistrationBase::<RegExpTwoByteTest, rt::MemberFn, DefaultRegistrationBaseI8U16>::with_domains_move::<InGrammarImpl, ASTNode, unsafe fn(*mut TupleStringBasicStringFlagsU16, *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>, BitGenRef), unsafe fn(*mut TupleStringBasicStringFlagsU16, *const TypedDomainConcept<TupleStringBasicStringFlagsU16>, *const CopyableAny)>(t_8.p(), {
                get_registration_with_fixture::<RegExpTwoByteTest, DefaultRegistrationBaseI8U16>(t_2.p(), {
                    *t.p() = string::with_s(c"RegExpTwoByteTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_s(c"RunRegExp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_s(c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                }, 174, rt::MemberFn::new(RegExpTest::<u16>::run_regexp_by_pointer_u16 as unsafe fn(*mut RegExpTest<u16>, *const string, *const Flags<i32, i32, i32>, *const vector<u16, allocator<u16>>)));
                t_2.live()
            }, {
                in_pattern_grammar(t_3.p());
                t_3.live()
            }, {
                arbitrary_flags(t_4.p());
                t_4.live()
            }, {
                arbitrary_two_bytes(t_5.p());
                t_5.live()
            });
            t_8.live()
        })
    };
}
