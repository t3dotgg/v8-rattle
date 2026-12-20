// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.h

use crate::lib::initializer_list::InitializerListMachineType;
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, TNode};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;

impl RawMachineAssembler {
    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
    ) -> *mut Node {
        Self::call_c_function_with_args(this, function, return_type, InitializerListMachineType::new())
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
        cargs_12: pair<MachineType, *mut Node>,
        cargs_13: pair<MachineType, *mut Node>,
        cargs_14: pair<MachineType, *mut Node>,
        cargs_15: pair<MachineType, *mut Node>,
        cargs_16: pair<MachineType, *mut Node>,
        cargs_17: pair<MachineType, *mut Node>,
        cargs_18: pair<MachineType, *mut Node>,
        cargs_19: pair<MachineType, *mut Node>,
        cargs_20: pair<MachineType, *mut Node>,
        cargs_21: pair<MachineType, *mut Node>,
        cargs_22: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[
                    cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12,
                    cargs_13, cargs_14, cargs_15, cargs_16, cargs_17, cargs_18, cargs_19, cargs_20, cargs_21, cargs_22,
                ] as *const [pair<MachineType, *mut Node>; 20]
                    as *const pair<MachineType, *mut Node>,
                __size: 20,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_node(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
        cargs_12: pair<MachineType, *mut Node>,
        cargs_13: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[
                    cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12, cargs_13,
                ] as *const [pair<MachineType, *mut Node>; 11]
                    as *const pair<MachineType, *mut Node>,
                __size: 11,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_machine_type_optional(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
        cargs_12: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11, cargs_12]
                    as *const [pair<MachineType, *mut Node>; 10]
                    as *const pair<MachineType, *mut Node>,
                __size: 10,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_node(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
        cargs_11: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11]
                    as *const [pair<MachineType, *mut Node>; 9]
                    as *const pair<MachineType, *mut Node>,
                __size: 9,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_optional(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
        cargs_10: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[cargs, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10]
                    as *const [pair<MachineType, *mut Node>; 8]
                    as *const pair<MachineType, *mut Node>,
                __size: 8,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[cargs, cargs_4, cargs_5] as *const [pair<MachineType, *mut Node>; 3]
                    as *const pair<MachineType, *mut Node>,
                __size: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_node(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[cargs, cargs_4] as *const [pair<MachineType, *mut Node>; 2]
                    as *const pair<MachineType, *mut Node>,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_optional(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            InitializerListMachineType {
                __begin: &[cargs] as *const [pair<MachineType, *mut Node>; 1] as *const pair<MachineType, *mut Node>,
                __size: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn add_node_with_n1_int32_t(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        args: TNode<Int32T>,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n1, args.to_node_ptr()];
        Self::add_node_with_input_count(this, op, (1usize + 1) as i32, &raw mut buffer as *const *mut Node)
    }
}
