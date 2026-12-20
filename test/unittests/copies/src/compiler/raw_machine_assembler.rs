// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/raw-machine-assembler.h

use crate::lib::initializer_list::initializer_list;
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
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::<pair<MachineType, *mut Node>>::new(),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_machine_type_pair(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
        cargs_3: pair<MachineType, *mut Node>,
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
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11,
                cargs_12, cargs_13, cargs_14, cargs_15, cargs_16, cargs_17, cargs_18, cargs_19, cargs_20,
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_node(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
        cargs_3: pair<MachineType, *mut Node>,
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
            initializer_list::of(&[
                cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10, cargs_11,
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_pair_machine_type_optional(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
        cargs_3: pair<MachineType, *mut Node>,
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
            initializer_list::of(&[
                cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9, cargs_10,
            ]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_node(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
        cargs_3: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
        cargs_9: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8, cargs_9]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair_machine_type_optional(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
        cargs_3: pair<MachineType, *mut Node>,
        cargs_4: pair<MachineType, *mut Node>,
        cargs_5: pair<MachineType, *mut Node>,
        cargs_6: pair<MachineType, *mut Node>,
        cargs_7: pair<MachineType, *mut Node>,
        cargs_8: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[cargs, cargs_2, cargs_3, cargs_4, cargs_5, cargs_6, cargs_7, cargs_8]),
        )
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_pair(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
        cargs_3: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(this, function, return_type, initializer_list::of(&[cargs, cargs_2, cargs_3]))
    }

    #[inline]
    pub unsafe fn call_c_function_node(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
        cargs_2: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(this, function, return_type, initializer_list::of(&[cargs, cargs_2]))
    }

    #[inline]
    pub unsafe fn call_c_function_machine_type_optional(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, *mut Node>,
    ) -> *mut Node {
        Self::call_c_function_with_args(this, function, return_type, initializer_list::of(&[cargs]))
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
