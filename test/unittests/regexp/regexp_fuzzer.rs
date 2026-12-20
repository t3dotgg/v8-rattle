// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regexp/regexp-fuzzer.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::Local;
use crate::lib::{functional, memory};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::functional::{NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{ConstructWithDomain, Delete, allocator, default_delete, unique_ptr};
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional_2};
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleFlagVariant, TupleI8Variant, TupleInRangeImpl, TupleOneOfImpl, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8,
};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::variant::{UnionAvailable, __copy_constructor, __traits_4, __union_1, variant};
use crate::lib::vector::{VectorConstructTransaction, vector};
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
use crate::src::heap::memory_pool::Ctor;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::string::String;
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_flags::{Flag, flag};
use crate::test_::unittests::copies::lib::tuple::TupleI8;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI8,
};
use crate::test_::unittests::regexp::regexp_grammar::in_pattern_grammar;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary, bit_flag_combination_of, container_of, container_of_vector, filter, in_range, just, just_vector, map,
    one_of_2, one_of_i8, one_of_vector_sequence_container_of_impl, printable_ascii_char,
};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase, SequenceContainerOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{Construct, DomainBase, New};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, TypedDomainConcept};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{Call, CallWithBits, MapImpl, MapImplFlag};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBaseI8U16, DefaultRegistrationBaseI8U8, Registration, RegistrationDefaultRegistrationBase,
    RegistrationWithDomainsBase, get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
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
    pub _of: PhantomData<T>,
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
        use_2!(Use::new(&mut RegExp::exec_single(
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
        let maybe_source = MaybeDirectHandle::from_maybe_handle(Factory::new_string_from_utf8(
            (*this).factory,
            string::to_basic_string_view(regexp_input),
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
            ConstVector::with_data(vector::data(test_input), vector::size(test_input)),
        );
        // Test the regexp on the subject, itself and an empty string.
        Self::test(this, regexp, DirectHandle::from_handle(subject));
        Self::test(this, regexp, source);
        Self::test(
            this,
            regexp,
            DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        bits = one_of_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, OneOfImplFlag>(
            &mut rt::scoped(BitFlagCombinationOfImpl::new_copy(bits_supporting_unicode)).0,
            &mut rt::scoped(BitFlagCombinationOfImpl::new_copy(bits_supporting_unicode_sets)).0
        )
    );
    rt::local!(flags, MapImplFlag);
    {
        rt::temp!(t, OneOfImplFlag);
        map(flags, ArbitraryFlagsClosure_2 { _empty: 0 }, {
            OneOfImplFlag::construct_copy(t.p(), bits);
            t.live()
        });
    }
    let _flags = rt::guard(flags);
    // Filter out any other incompatibilities.
    *ret = {
        rt::temp!(t, MapImplFlag);
        rt::temp!(t_2, FilterImpl<Flags<i32, i32, i32>>);
        filter::<MapImplFlag, ArbitraryFlagsClosure, Flags<i32, i32, i32>, TupleFlagVariant>(
            t_2.p(),
            ArbitraryFlagsClosure { _empty: 0 },
            {
                MapImplFlag::construct_copy(t.p(), flags);
                t.live()
            },
        );
        Domain::new(t_2.live() as *mut DomainBase<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>, CopyableAny>)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure_2 {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, bits: Flag) -> Flags<i32, i32, i32> { Flags::from_flag(bits) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryFlagsClosure {
    pub _empty: u8,
}

impl ArbitraryFlagsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, f: Flags<i32, i32, i32>) -> bool { RegExp::verify_flags(f) }
}

rt::forward!(ArbitraryFlagsClosure_2 as CallWithBits<Flag, Flags<i32, i32, i32>>: call(this: *const Self, bits: Flag) -> Flags<i32, i32, i32> = Self::call);
rt::forward!(ArbitraryFlagsClosure as CallWithSeed<Flags<i32, i32, i32>, bool, 0, 0>: call(this: *const Self, f: Flags<i32, i32, i32>) -> bool = Self::call);

/// Domain over bytes for a test string to test regular expressions on.
/// The resulting strings will consist of a fixed example, simple strings
/// of just a, b and space, strings with printable ascii characters and
/// strings with arbitrary characters.
pub unsafe fn arbitrary_bytes<T: Copy>(
    ret: *mut Domain<vector<T, allocator<T>>>,
    example: *const vector<T, allocator<T>>,
) where
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + New<ElementOfImpl<vector<T, allocator<T>>>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    VectorConstructTransaction<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    DomainModel<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        T,
    >: rt::Destroy
        + Construct<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
        >,
    MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
        >,
    DomainModel<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        T,
    >: rt::Destroy
        + Construct<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >,
    MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
        >,
    ArbitraryImpl<T>: rt::Destroy + domain_core::New,
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
    VectorConstructTransaction<
        DictionaryEntry<vector<T, allocator<T>>>,
        allocator<DictionaryEntry<vector<T, allocator<T>>>>,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>,
    >: rt::Destroy,
    DomainModel<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + Construct<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        > + ConstructWithDomain<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        >,
    ElementOfImpl<vector<T, allocator<T>>>: rt::Destroy,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        list<TupleI8Variant, allocator<TupleI8Variant>>,
    >: rt::Destroy
        + Ctor<
            *mut SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        list<TupleI8, allocator<TupleI8>>,
    >: rt::Destroy
        + Ctor<
            *mut SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >: rt::Destroy
        + Ctor<
            *mut SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >,
    unique_ptr<
        DomainModel<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            vector<T, allocator<T>>,
        >,
        default_delete<
            DomainModel<
                OneOfImpl<
                    ElementOfImpl<vector<T, allocator<T>>>,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            OneOfImplI8,
                            T,
                            TupleI8Variant,
                            TupleOneOfImpl<OneOfImplI8>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            InRangeImpl<i8>,
                            T,
                            TupleI8,
                            TupleInRangeImpl<InRangeImpl<i8>>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8, allocator<TupleI8>>,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    vector<T, allocator<T>>,
                >,
                vector<T, allocator<T>>,
            >,
        >,
    >: rt::Destroy,
    OneOfImpl<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New + NewCopy + NewMove,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>:
        functional::New + NewMove + NewCopy,
{
    let signed_to_unsigned = ArbitraryBytesClosure::<T> { _empty: 0, _of: PhantomData };
    rt::object!(
        ElementOfImpl<vector<T, allocator<T>>>,
        just_example = just_vector::<T>(&mut rt::scoped(vector::new_copy(example)).0)
    );
    rt::local!(
        simple_char,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >
    );
    {
        rt::temp!(t, InRangeImpl<i8>);
        rt::temp!(t_2, ElementOfImpl<i8>);
        rt::temp!(t_3, OneOfImplI8);
        one_of_i8(
            t_3.p(),
            {
                in_range(t.p(), b'a' as i8, b'b' as i8);
                t.live()
            },
            {
                just::<i8>(t_2.p(), b' ' as i8);
                t_2.live()
            },
        );
        map::<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >(simple_char, signed_to_unsigned, t_3.live());
    }
    let _simple_char = rt::guard(simple_char);
    rt::local!(
        simple_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >
    );
    {
        rt::temp!(
            t,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >
        );
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >
        );
        container_of::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
        >(t_2.p(), {
            MapImpl::<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >::construct_copy(t.p(), simple_char);
            t.live()
        });
        <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >>::construct_copy(
            simple_chars,
            ContainerOfImplBase::with_max_size(
                t_2.live()
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<
                                ArbitraryBytesClosure<T>,
                                OneOfImplI8,
                                T,
                                TupleI8Variant,
                                TupleOneOfImpl<OneOfImplI8>,
                                vector<T, allocator<T>>,
                            >,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                        >,
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            OneOfImplI8,
                            T,
                            TupleI8Variant,
                            TupleOneOfImpl<OneOfImplI8>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                    >,
                10,
            ),
        );
    }
    let _simple_chars = rt::guard(simple_chars);
    rt::local!(
        printable_char,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >
    );
    {
        rt::temp!(t, InRangeImpl<i8>);
        printable_ascii_char(t.p());
        map::<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >(printable_char, signed_to_unsigned, t.live());
    }
    let _printable_char = rt::guard(printable_char);
    rt::local!(
        printable_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >
    );
    {
        rt::temp!(
            t,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >
        );
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >
        );
        container_of::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
        >(t_2.p(), {
            MapImpl::<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >::construct_copy(t.p(), printable_char);
            t.live()
        });
        <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >>::construct_copy(
            printable_chars,
            ContainerOfImplBase::with_max_size(
                t_2.live()
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            MapImpl<
                                ArbitraryBytesClosure<T>,
                                InRangeImpl<i8>,
                                T,
                                TupleI8,
                                TupleInRangeImpl<InRangeImpl<i8>>,
                                vector<T, allocator<T>>,
                            >,
                            list<TupleI8, allocator<TupleI8>>,
                        >,
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            InRangeImpl<i8>,
                            T,
                            TupleI8,
                            TupleInRangeImpl<InRangeImpl<i8>>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8, allocator<TupleI8>>,
                    >,
                10,
            ),
        );
    }
    let _printable_chars = rt::guard(printable_chars);
    rt::local!(
        arbitrary_chars,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >
    );
    {
        rt::temp!(t, ArbitraryImpl<T>);
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >
        );
        container_of_vector::<
            ArbitraryImpl<T>,
            T,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >(t_2.p(), {
            arbitrary::<T>(t.p());
            t.live()
        });
        SequenceContainerOfImpl::<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::construct_copy(
            arbitrary_chars,
            ContainerOfImplBase::with_max_size(
                t_2.live()
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            ArbitraryImpl<T>,
                            vector<T, allocator<T>>,
                            ContainerDictionary<vector<T, allocator<T>>>,
                            optional_2<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_move_base<
                                    DictionaryEntry<vector<T, allocator<T>>>,
                                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                                >,
                            >,
                        >,
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                10,
            ),
        );
    }
    let _arbitrary_chars = rt::guard(arbitrary_chars);
    *ret = {
        rt::temp!(t, ElementOfImpl<vector<T, allocator<T>>>);
        rt::temp!(
            t_2,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >
        );
        rt::temp!(
            t_3,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >
        );
        rt::temp!(
            t_4,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >
        );
        rt::temp!(
            t_5,
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >
        );
        one_of_vector_sequence_container_of_impl::<T>(
            t_5.p(),
            {
                *t.p() = <ElementOfImpl<vector<T, allocator<T>>>>::new_copy_vector_element_of_impl(just_example);
                t.live()
            },
            {
                <SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >>::construct_copy(t_2.p(), simple_chars);
                t_2.live()
            },
            {
                <SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >>::construct_copy(t_3.p(), printable_chars);
                t_3.live()
            },
            {
                SequenceContainerOfImpl::<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >::construct_copy(t_4.p(), arbitrary_chars);
                t_4.live()
            },
        );
        Domain::<vector<T, allocator<T>>>::new::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >(t_5.live()
            as *mut DomainBase<
                OneOfImpl<
                    ElementOfImpl<vector<T, allocator<T>>>,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            OneOfImplI8,
                            T,
                            TupleI8Variant,
                            TupleOneOfImpl<OneOfImplI8>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        MapImpl<
                            ArbitraryBytesClosure<T>,
                            InRangeImpl<i8>,
                            T,
                            TupleI8,
                            TupleInRangeImpl<InRangeImpl<i8>>,
                            vector<T, allocator<T>>,
                        >,
                        list<TupleI8, allocator<TupleI8>>,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    vector<T, allocator<T>>,
                >,
                vector<T, allocator<T>>,
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArbitraryBytesClosure<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl ArbitraryBytesClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, cr: i8) -> u8 { cr as u8 }
}

impl ArbitraryBytesClosure<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, cr: i8) -> u16 { cr as u16 }
}

rt::forward!(ArbitraryBytesClosure<u8> as Call<i8, u8>: call(this: *const Self, cr: i8) -> u8 = Self::call);
rt::forward!(ArbitraryBytesClosure<u16> as Call<i8, u16>: call(this: *const Self, cr: i8) -> u16 = Self::call);

pub unsafe fn arbitrary_one_bytes(ret: *mut Domain<vector<u8, allocator<u8>>>) {
    arbitrary_bytes::<u8>(
        ret,
        &rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[b'f', b'o', b'o', b'b', b'a', b'r']))).0,
    );
}

pub unsafe fn arbitrary_two_bytes(ret: *mut Domain<vector<u16, allocator<u16>>>) {
    arbitrary_bytes::<u16>(
        ret,
        &rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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

rt::forward!(RegExpOneByteTest as memory::Construct: construct(this: *mut Self) = Self::construct);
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
            RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
            RegExpOneByteTest,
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
                    *t.p() = string::with_value(c"RegExpOneByteTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_value(c"RunRegExp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_value(c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(), rt::zeroed!(allocator<i8>));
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

rt::forward!(RegExpTwoByteTest as memory::Construct: construct(this: *mut Self) = Self::construct);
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
        type_info: ptr::null(),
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
            RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
            RegExpTwoByteTest,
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
                    *t.p() = string::with_value(c"RegExpTwoByteTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }, {
                    *t_6.p() = string::with_value(c"RunRegExp".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, {
                    *t_7.p() = string::with_value(c"../../test/unittests/regexp/regexp-fuzzer.cc".as_ptr(), rt::zeroed!(allocator<i8>));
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
