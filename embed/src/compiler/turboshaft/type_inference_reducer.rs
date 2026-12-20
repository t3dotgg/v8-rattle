// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/type_inference_reducer.rs, or alone.

use super::*;

impl<Next: Copy> TypeInferenceReducer<Next> {
    #[inline]
    pub unsafe fn refine_types_after_branch<T: Copy>(
        this: *mut Self,
        branch: *const BranchOp,
        mut new_block: *mut Block,
        mut then_branch: bool,
    ) where
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
            ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
            ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        rt::local!(refinements, BranchRefinements);
        {
            rt::temp!(t, function_3<*mut OpIndex, Type>);
            rt::temp!(t_2, function_5<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>);
            function_3::<*mut OpIndex, Type>::construct_2::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>(
                t.p(),
                TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next> { this_: this },
            );
            BranchRefinements::construct(refinements, t.live(), {
                function_5::<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>::construct::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<Next>,
                >(
                    t_2.p(),
                    TypeInferenceReducerRefineTypesAfterBranchClosure::<Next> {
                        this_: this,
                        new_block: &raw mut new_block,
                        then_branch: &raw mut then_branch,
                    },
                );
                t_2.live()
            });
        }
        let _refinements = rt::guard(refinements);
        // Inspect branch condition.
        let condition = Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            BranchOp::condition(branch).base,
        ) as *const Operation;
        BranchRefinements::refine_types(
            refinements,
            condition,
            then_branch,
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
        );
    }
}
