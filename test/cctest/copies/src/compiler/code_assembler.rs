// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_3;
use crate::lib::utility::pair;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::code_assembler::CodeAssembler;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::test_::cctest::test_code_stub_assembler::TestTransitionLookupResult;
use rt::{Place as _, Ptr, Text as _};

impl CodeAssembler {
    #[inline]
    pub unsafe fn smi_constant_test_transition_lookup_result(&self, value: TestTransitionLookupResult) -> TNode<Smi> {
        self.smi_constant_i32(value as i32)
    }

    #[inline]
    pub unsafe fn heap_constant_no_hole_heap_object(&self, object: Handle_2<HeapObject>) -> TNode<HeapObject> {
        self.unchecked_cast_t_node::<HeapObject, _>(self.untyped_heap_constant_no_hole(object))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn call_c_function_with_10_cargs(
        &self,
        function: Ptr<Node>,
        return_type: optional_3<MachineType>,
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
    ) -> Ptr<Node> {
        self.call_c_function_with_args(
            function,
            return_type,
            initializer_list::of(&[
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_2),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_3),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_4),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_5),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_6),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_7),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_8),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_9),
                pair::<MachineType, Ptr<Node>>::from_pair_copy(cargs_10),
            ]),
        )
    }
}
