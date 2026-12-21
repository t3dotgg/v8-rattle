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

use std::ptr;
use crate::lib::memory::{UniquePtrSymbolsTestCreateTest, allocator, make_unique};
use crate::lib::ostream::print_str;
use crate::lib::string::string;
use crate::src::base::logging::{check, check_gt};
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::{is_name_heap_object, is_symbol_heap_object};
use crate::src::objects::name::{Symbol, is_unique_name_heap_object};
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::tagged::TaggedObject;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsTestCreateTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SymbolsTestCreateTest, base: InternalTestWithIsolate);

impl SymbolsTestCreateTest {
    pub unsafe fn test_body(&self) {
        let num_symbols: i32 = 30;
        rt::local!(symbols, [Handle_2<Symbol>; 30]);
        rt::construct_array(symbols.cast::<Handle_2<Symbol>>(), rt::len(symbols), |e_1| {
            *e_1.m() = Handle_2::<Symbol>::new()
        });
        rt::object!(os = StdoutStream::construct());
        for i in 0..num_symbols {
            *symbols.cast::<Handle_2<Symbol>>().offset(i as isize).m() =
                self.isolate().factory().new_symbol(AllocationType::Old);
            check!(
                is_name_heap_object((*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base),
                c"IsName(*symbols[i])"
            );
            check!(
                is_symbol_heap_object((*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base),
                c"IsSymbol(*symbols[i])"
            );
            check!(symbols.cast::<Handle_2<Symbol>>().offset(i as isize).has_hash_code(), c"symbols[i]->HasHashCode()");
            check!(
                is_unique_name_heap_object((*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base),
                c"IsUniqueName(*symbols[i])"
            );
            check_gt!(symbols.cast::<Handle_2<Symbol>>().offset(i as isize).hash(), 0, c"symbols[i]->hash() > 0u");
            print_str(
                print_brief(
                    os.cast(),
                    Ptr::to(&mut Brief::new(
                        (*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base.base,
                    )),
                ),
                c"\n".p(),
            );
        }
        TestWithIsolate::invoke_minor_gc(self, Ptr::null());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        // All symbols should be distinct.
        for i in 0..num_symbols {
            check!(
                Object::same_value(
                    TaggedObject::from_tagged_impl(
                        (*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base.base
                    ),
                    TaggedObject::from_tagged_impl(
                        (*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base.base
                    )
                ),
                c"Object::SameValue(*symbols[i], *symbols[i])"
            );
            for j in i + 1..num_symbols {
                check!(
                    !Object::same_value(
                        TaggedObject::from_tagged_impl(
                            (*symbols.cast::<Handle_2<Symbol>>().offset(i as isize)).deref().base.base
                        ),
                        TaggedObject::from_tagged_impl(
                            (*symbols.cast::<Handle_2<Symbol>>().offset(j as isize)).deref().base.base
                        )
                    ),
                    c"!Object::SameValue(*symbols[i], *symbols[j])"
                );
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SymbolsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Create".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/symbols-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/symbols-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/symbols-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSymbolsTestCreateTest>(TestFactoryImpl::<
                    SymbolsTestCreateTest,
                >::new_symbols_test_create_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SymbolsTestCreateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SYMBOLS_TEST_CREATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
        type_info: ptr::null(),
        slots: SymbolsTestCreateTestVtable {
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
