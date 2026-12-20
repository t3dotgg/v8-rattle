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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::CmpGTImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_Symbol;
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_object::{IsName_Tagged_HeapObject, IsSymbol_Tagged_HeapObject};
use crate::src::objects::name::{IsUniqueName_Tagged_HeapObject, Name};
use crate::src::objects::objects::{Brief, Object, op_shl};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_6314, unique_ptr_9194};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::{internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsTest_Create_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolsTest_Create_Test_vtable {
    pub destroy: unsafe fn(*mut SymbolsTest_Create_Test),
    pub delete: unsafe fn(*mut SymbolsTest_Create_Test),
    pub SetUp: unsafe fn(*mut SymbolsTest_Create_Test),
    pub TearDown: unsafe fn(*mut SymbolsTest_Create_Test),
    pub TestBody: unsafe fn(*mut SymbolsTest_Create_Test),
    pub Setup: unsafe fn(*mut SymbolsTest_Create_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SymbolsTest_Create_Test_VTABLE: rt::Const<(rt::VTable<SymbolsTest_Create_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SymbolsTest_Create_Test_vtable {
            destroy: SymbolsTest_Create_Test::dtor,
            delete: |p0| unsafe {
                SymbolsTest_Create_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SymbolsTest_Create_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SymbolsTest_Create_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const SymbolsTest_Create_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumSymbols: i32 = 30;
        let mut symbols: [Handle_Symbol; 30] = {
            rt::local!(v_1, [Handle_Symbol; 30]);
            rt::construct_array(v_1 as *mut Handle_Symbol, 30usize, |e_2| *e_2 = Handle_Symbol::new());
            *v_1
        };
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        for i in 0..kNumSymbols {
            *(&raw mut symbols as *mut Handle_Symbol).offset(i as isize) = Factory::NewSymbol(
                Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
                allocation_type::kOld,
            );
            rt::check!(
                IsName_Tagged_HeapObject(
                    (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base
                ),
                V8_Fatal,
                c"IsName(*symbols[i])"
            );
            rt::check!(
                IsSymbol_Tagged_HeapObject(
                    (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base
                ),
                V8_Fatal,
                c"IsSymbol(*symbols[i])"
            );
            rt::check!(
                Name::HasHashCode(
                    (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_arrow().op_arrow() as *const Name
                ),
                V8_Fatal,
                c"symbols[i]->HasHashCode()"
            );
            rt::check!(
                IsUniqueName_Tagged_HeapObject(
                    (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base
                ),
                V8_Fatal,
                c"IsUniqueName(*symbols[i])"
            );
            let _cmp = CmpGTImpl_u32_u32(
                Name::hash(
                    (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_arrow().op_arrow() as *const Name
                ),
                0,
            );
            rt::check!(_cmp, V8_Fatal, c"symbols[i]->hash() > 0u");
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    os as *mut ostream,
                    &Brief::new_1((*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base.base),
                ),
                c"\n".as_ptr(),
            );
        }
        v8_TestWithIsolate::InvokeMinorGC(this as *mut v8_TestWithIsolate, std::ptr::null_mut::<Isolate>());
        v8_TestWithIsolate::InvokeMajorGC(this as *mut v8_TestWithIsolate, std::ptr::null_mut::<Isolate>());
        // All symbols should be distinct.
        for i in 0..kNumSymbols {
            rt::check!(
                Object::SameValue(
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base.base
                    ),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base.base
                    )
                ),
                V8_Fatal,
                c"Object::SameValue(*symbols[i], *symbols[i])"
            );
            for j in i.wrapping_add(1)..kNumSymbols {
                rt::check!(
                    !Object::SameValue(
                        Tagged_Object::new_TaggedImpl_1_usize(
                            (*(&raw mut symbols as *mut Handle_Symbol).offset(i as isize)).op_deref().base.base
                        ),
                        Tagged_Object::new_TaggedImpl_1_usize(
                            (*(&raw mut symbols as *mut Handle_Symbol).offset(j as isize)).op_deref().base.base
                        )
                    ),
                    V8_Fatal,
                    c"!Object::SameValue(*symbols[i], *symbols[j])"
                );
            }
        }
    }
}

pub static SymbolsTest_Create_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SymbolsTest_Create_Test_test_info_() {
    *SymbolsTest_Create_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9194);
        string::ctor_0(t_1.p(), c"SymbolsTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Create".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/symbols-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/symbols-unittest.cc".as_ptr(),
                46,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/symbols-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_9194::release({
                *t_4.p() = make_unique_6314();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SymbolsTest_Create_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
