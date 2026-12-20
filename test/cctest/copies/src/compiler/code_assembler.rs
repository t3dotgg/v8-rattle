// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::test_::cctest::test_code_stub_assembler::TestTransitionLookupResult;

impl CodeAssembler {
    #[inline]
    pub unsafe fn smi_constant_test_transition_lookup_result(
        this: *mut Self,
        value: TestTransitionLookupResult,
    ) -> TNode<Smi> {
        Self::smi_constant_i32(this, value as i32)
    }

    #[inline]
    pub unsafe fn heap_constant_no_hole_heap_object(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::unchecked_cast_t_node::<HeapObject, _>(this, Self::untyped_heap_constant_no_hole(this, object))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function_with_10_cargs(
        this: *mut Self,
        function: *mut Node,
        return_type: optional<MachineType>,
        cargs: pair<MachineType, TNode<IntPtrT>>,
        cargs_2: pair<MachineType, TNode<IntPtrT>>,
        cargs_3: pair<MachineType, TNode<IntPtrT>>,
        cargs_4: pair<MachineType, TNode<IntPtrT>>,
        cargs_5: pair<MachineType, TNode<IntPtrT>>,
        cargs_6: pair<MachineType, TNode<IntPtrT>>,
        cargs_7: pair<MachineType, TNode<IntPtrT>>,
        cargs_8: pair<MachineType, TNode<IntPtrT>>,
        cargs_9: pair<MachineType, TNode<IntPtrT>>,
        cargs_10: pair<MachineType, TNode<IntPtrT>>,
    ) -> *mut Node {
        Self::call_c_function_with_args(
            this,
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, *mut Node>::from_pair_copy(cargs),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_2),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_3),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_4),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_5),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_6),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_7),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_8),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_9),
                pair::<MachineType, *mut Node>::from_pair_copy(cargs_10),
            ]),
        )
    }
}
