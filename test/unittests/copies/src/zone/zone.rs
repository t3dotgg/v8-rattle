// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_83bf0, __policy_storage};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::node::Node;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use crate::test_::common::node_observer_tester::{CreationObserver, ModificationObserver};
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    TestSloppyEqualityFactory_JSEqual_Lambda, TestSloppyEqualityFactory_OperatorChange_Lambda_46,
    TestSloppyEqualityFactory_OperatorChange_Lambda_49, TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
};
use crate::test_::unittests::compiler::value_numbering_reducer_unittest::TestOperator;

impl Zone {
    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn New_OptimizedCompilationInfo(
        this: *mut Self,
        debug_name: basic_string_view<i8, char_traits_i8>,
        zone: *mut Self,
        code_kind: CodeKind,
        builtin: Builtin,
    ) -> *mut OptimizedCompilationInfo {
        let memory = Self::Allocate(this, size_of::<OptimizedCompilationInfo>());
        let p_1 = memory as *mut OptimizedCompilationInfo;
        OptimizedCompilationInfo::ctor(p_1, debug_name, zone, code_kind, builtin);
        p_1
    }

    #[inline]
    pub unsafe fn internal_New_CreationObserver_Lambda_Lambda_ref_102_8c86f(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactory_SpeculativeNumberEqual_Lambda,
    ) -> *mut CreationObserver {
        let memory = Self::Allocate(this, size_of::<CreationObserver>());
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *const Node>);
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_ctor_Lambda_void_Lambda_647_4dc1f(
                t_2.p(),
                *args,
            );
            rt::new_at(memory as *mut CreationObserver, CreationObserver::new(t_2.live()))
        }
    }

    #[inline]
    pub unsafe fn internal_New_CreationObserver_Lambda_Lambda_ref_102_acc3e(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactory_JSEqual_Lambda,
    ) -> *mut CreationObserver {
        let memory = Self::Allocate(this, size_of::<CreationObserver>());
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *const Node>);
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_ctor_Lambda_void_Lambda_647_479c6(
                t_2.p(),
                *args,
            );
            rt::new_at(memory as *mut CreationObserver, CreationObserver::new(t_2.live()))
        }
    }

    #[inline]
    pub unsafe fn New_fc2a(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_46,
        args_2: *mut TestSloppyEqualityFactory_OperatorChange_Lambda_49,
    ) -> *mut ModificationObserver {
        let memory = Self::Allocate(this, size_of::<ModificationObserver>());
        {
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *const Node>);
            rt::temp!(t_3, __Cr_function_fn_83bf0);
            let p_1 = memory as *mut ModificationObserver;
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_ctor_Lambda_void_Lambda_647_764c0(
                t_2.p(),
                *args,
            );
            ModificationObserver::ctor(p_1, t_2.live(), {
                __Cr_function_fn_83bf0::__Cr_ctor_Lambda_void_Lambda_647_a374d(t_3.p(), *args_2);
                t_3.live()
            });
            p_1
        }
    }

    #[inline]
    pub unsafe fn New_TestOperator(
        this: *mut Self,
        opcode: u16,
        properties: Flags<u8, u8>,
        value_in: usize,
        value_out: usize,
    ) -> *mut TestOperator {
        let memory = Self::Allocate(this, size_of::<TestOperator>());
        let p_1 = memory as *mut TestOperator;
        TestOperator::ctor(p_1, opcode, properties, value_in, value_out);
        p_1
    }
}
