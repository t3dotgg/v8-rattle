// Copyright 2013 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/objects/symbols-unittest.cc

use crate::lib::memory::{UniquePtrSymbolsTestCreateTest, allocator, make_unique};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::common::globals::{AllocationType, HeapObjectReferenceType};
use crate::src::copies::base::logging::cmp_gt_impl_lhs_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_object::{is_name_heap_object, is_symbol_heap_object};
use crate::src::objects::name::{Name, Symbol, is_unique_name_heap_object};
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::tagged::TaggedObject;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsTestCreateTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SymbolsTestCreateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let num_symbols: i32 = 30;
        rt::local!(symbols, [Handle<Symbol>; 30]);
        rt::construct_array(symbols as *mut Handle<Symbol>, rt::len(symbols), |e_1| *e_1 = Handle::<Symbol>::new());
        rt::object!(os = StdoutStream::construct());
        for i in 0..num_symbols {
            *(symbols as *mut Handle<Symbol>).offset(i as isize) = Factory::new_symbol(
                Isolate::factory(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                )),
                AllocationType::Old,
            );
            check!(
                is_name_heap_object((*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base),
                c"IsName(*symbols[i])"
            );
            check!(
                is_symbol_heap_object((*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base),
                c"IsSymbol(*symbols[i])"
            );
            check!(
                Name::has_hash_code(
                    (*(symbols as *mut Handle<Symbol>).offset(i as isize)).arrow().arrow() as *const Name
                ),
                c"symbols[i]->HasHashCode()"
            );
            check!(
                is_unique_name_heap_object((*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base),
                c"IsUniqueName(*symbols[i])"
            );
            let _cmp = cmp_gt_impl_lhs_u32(
                Name::hash((*(symbols as *mut Handle<Symbol>).offset(i as isize)).arrow().arrow() as *const Name),
                0,
            );
            rt::check!(_cmp, v8_fatal, c"symbols[i]->hash() > 0u");
            print_str(
                print_brief(
                    os as *mut basic_ostream,
                    &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                        (*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base.base,
                    ),
                ),
                c"\n".as_ptr(),
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        // All symbols should be distinct.
        for i in 0..num_symbols {
            check!(
                Object::same_value(
                    TaggedObject::from_tagged_impl(
                        (*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base.base
                    ),
                    TaggedObject::from_tagged_impl(
                        (*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base.base
                    )
                ),
                c"Object::SameValue(*symbols[i], *symbols[i])"
            );
            for j in i + 1..num_symbols {
                check!(
                    !Object::same_value(
                        TaggedObject::from_tagged_impl(
                            (*(symbols as *mut Handle<Symbol>).offset(i as isize)).deref().base.base
                        ),
                        TaggedObject::from_tagged_impl(
                            (*(symbols as *mut Handle<Symbol>).offset(j as isize)).deref().base.base
                        )
                    ),
                    c"!Object::SameValue(*symbols[i], *symbols[j])"
                );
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
        rt::temp!(t_4, UniquePtrSymbolsTestCreateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SymbolsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Create".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/symbols-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/symbols-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/symbols-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrSymbolsTestCreateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SymbolsTestCreateTest>>(TestFactoryImplVtable::<
                    SymbolsTestCreateTest,
                >::new_symbols_test_create_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SymbolsTestCreateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const SYMBOLS_TEST_CREATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsTestCreateTestVtable {
    pub destroy: unsafe fn(*mut SymbolsTestCreateTest),
    pub delete: unsafe fn(*mut SymbolsTestCreateTest),
    pub set_up: unsafe fn(*mut SymbolsTestCreateTest),
    pub tear_down: unsafe fn(*mut SymbolsTestCreateTest),
    pub test_body: unsafe fn(*mut SymbolsTestCreateTest),
    pub setup: unsafe fn(*mut SymbolsTestCreateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SYMBOLS_TEST_CREATE_TEST_VTABLE: rt::Const<(rt::VTable<SymbolsTestCreateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SymbolsTestCreateTestVtable {
            destroy: SymbolsTestCreateTest::destroy,
            delete: |p0| unsafe {
                SymbolsTestCreateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SymbolsTestCreateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
