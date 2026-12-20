// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::lib::functional::{__policy_storage, function, function_4};
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObservableNodeState;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use crate::test_::common::node_observer_tester::ModificationObserver;
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    TestSloppyEqualityFactoryOperatorChangeClosure, TestSloppyEqualityFactoryOperatorChangeClosure_2,
};
use crate::test_::unittests::compiler::value_numbering_reducer_unittest::TestOperator;

impl Zone {
    /// Allocates memory for T instance and constructs object by calling respective
    /// Args... constructor.
    ///
    /// When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    /// associated with the T type.
    #[inline]
    pub unsafe fn make_optimized_compilation_info(
        this: *mut Self,
        debug_name: string_view,
        zone: *mut Self,
        code_kind: CodeKind,
        builtin: Builtin,
    ) -> *mut OptimizedCompilationInfo {
        let memory = Self::allocate(this, size_of::<OptimizedCompilationInfo>());
        let p = memory as *mut OptimizedCompilationInfo;
        OptimizedCompilationInfo::construct(p, debug_name, zone, code_kind, builtin);
        p
    }

    #[inline]
    pub unsafe fn make_with_args_modification_observer(
        this: *mut Self,
        args: *mut TestSloppyEqualityFactoryOperatorChangeClosure,
        args_2: *mut TestSloppyEqualityFactoryOperatorChangeClosure_2,
    ) -> *mut ModificationObserver {
        let memory = Self::allocate(this, size_of::<ModificationObserver>());
        {
            rt::temp!(t, function<*const __policy_storage, *const Node>);
            rt::temp!(t_2, function_4<*const Node, *const ObservableNodeState, i32>);
            let p = memory as *mut ModificationObserver;
            function::<*const __policy_storage, *const Node>::construct::<TestSloppyEqualityFactoryOperatorChangeClosure>(
                t.p(),
                *args,
            );
            ModificationObserver::construct(p, t.live(), {
                function_4::<*const Node, *const ObservableNodeState, i32>::construct::<
                    TestSloppyEqualityFactoryOperatorChangeClosure_2,
                >(t_2.p(), *args_2);
                t_2.live()
            });
            p
        }
    }

    #[inline]
    pub unsafe fn make_test_operator(
        this: *mut Self,
        opcode: u16,
        properties: Flags<OperatorProperty, u8>,
        value_in: usize,
        value_out: usize,
    ) -> *mut TestOperator {
        let memory = Self::allocate(this, size_of::<TestOperator>());
        let p = memory as *mut TestOperator;
        TestOperator::construct(p, opcode, properties, value_in, value_out);
        p
    }
}
