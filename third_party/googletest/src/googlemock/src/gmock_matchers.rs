// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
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
// From third_party/googletest/src/googlemock/src/gmock-matchers.cc

use crate::imports::rand;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::src::copies::lib::__vector::vector::{vector_const_i8_ptr, vector_i8, vector_pair_usize_usize};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_pair_usize_usize_ptr, op_eq___wrap_iter_const_pair_usize_usize_ptr_ref,
};
use crate::test_::common::copies::lib::__vector::vector::vector_b99f;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatchMatrix, UnorderedElementsAreMatcherImplBase, UnorderedMatcherRequire,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{
    ConvertIdentifierNameToWords, JoinAsKeyValueTuple,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, MatcherDescriberInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, op_shl};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTEST_FATAL, GTestLog};
use crate::third_party::googletest::src::googletest::src::gtest::IsTrue;

pub unsafe fn FormatMatcherDescription(
    ret: *mut string,
    negation: bool,
    matcher_name: *const i8,
    param_names: *const vector_const_i8_ptr,
    param_values: *const vector_string,
) {
    let mut result = rt::room!(string);
    ConvertIdentifierNameToWords(&raw mut result, matcher_name);
    let _result = rt::guard(&raw mut result);
    if !vector_string::__Cr_empty_const_18faa(param_values) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c" ".as_ptr(), {
                JoinAsKeyValueTuple(t_2.p(), param_names, param_values);
                t_2.live()
            });
            string::op_add_assign_string_ref(&raw mut result, t_1.live())
        };
    }
    {
        rt::temp!(t_3, string);
        if negation {
            op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"not (".as_ptr(), &raw const result);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_3.live(), c")".as_ptr());
        } else {
            string::__Cr_ctor_string_ref_366d5(ret, &raw const result);
        }
    }
}

// FindMaxBipartiteMatching and its helper class.
//
// Uses the well-known Ford-Fulkerson max flow method to find a maximum
// bipartite matching. Flow is considered to be from left to right.
// There is an implicit source node that is connected to all of the left
// nodes, and an implicit sink node that is connected to all of the
// right nodes. All edges have unit capacity.
//
// Neither the flow graph nor the residual flow graph are represented
// explicitly. Instead, they are implied by the information in 'graph' and
// a vector<int> called 'left_' whose elements are initialized to the
// value kUnused. This represents the initial state of the algorithm,
// where the flow graph is empty, and the residual flow graph has the
// following edges:
//   - An edge from source to each left_ node
//   - An edge from each right_ node to sink
//   - An edge from each left_ node to each right_ node, if the
//     corresponding edge exists in 'graph'.
//
// When the TryAugment() method adds a flow, it sets left_[l] = r for some
// nodes l and r. This induces the following changes:
//   - The edges (source, l), (l, r), and (r, sink) are added to the
//     flow graph.
//   - The same three edges are removed from the residual flow graph.
//   - The reverse edges (l, source), (r, l), and (sink, r) are added
//     to the residual flow graph, which is a directional graph
//     representing unused flow capacity.
//
// When the method augments a flow (moving left_[l] from some r1 to some
// other r2), this can be thought of as "undoing" the above steps with
// respect to r1 and "redoing" them with respect to r2.
//
// It bears repeating that the flow graph and residual flow graph are
// never represented explicitly, but can be derived by looking at the
// information in 'graph' and in left_.
//
// As an optimization, there is a second vector<int> called right_ which
// does not provide any new information. Instead, it enables more
// efficient queries about edges entering or leaving the right-side nodes
// of the flow or residual flow graphs. The following invariants are
// maintained:
//
// left[l] == kUnused or right[left[l]] == l
// right[r] == kUnused or left[right[r]] == r
//
// . [ source ]                                        .
// .   |||                                             .
// .   |||                                             .
// .   ||\--> left[0]=1  ---\    right[0]=-1 ----\     .
// .   ||                   |                    |     .
// .   |\---> left[1]=-1    \--> right[1]=0  ---\|     .
// .   |                                        ||     .
// .   \----> left[2]=2  ------> right[2]=2  --\||     .
// .                                           |||     .
// .         elements           matchers       vvv     .
// .                                         [ sink ]  .
//
// See Also:
//   [1] Cormen, et al (2001). "Section 26.2: The Ford-Fulkerson method".
//       "Introduction to Algorithms (Second ed.)", pp. 651-664.
//   [2] "Ford-Fulkerson algorithm", Wikipedia,
//       'https://en.wikipedia.org/wiki/Ford%E2%80%93Fulkerson_algorithm'
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxBipartiteMatchState {
    pub graph_: *const MatchMatrix,
    // Each element of the left_ vector represents a left hand side node
    // (i.e. an element) and each element of right_ is a right hand side
    // node (i.e. a matcher). The values in the left_ vector indicate
    // outflow from that node to a node on the right_ side. The values
    // in the right_ indicate inflow, and specify which left_ node is
    // feeding that right_ node, if any. For example, left_[3] == 1 means
    // there's a flow from element #3 to matcher #1. Such a flow would also
    // be redundantly represented in the right_ vector as right_[1] == 3.
    // Elements of left_ and right_ are either kUnused or mutually
    // referent. Mutually referent means that left_[right_[i]] = i and
    // right_[left_[i]] = i.
    pub left_: vector_usize,
    pub right_: vector_usize,
}

impl rt::Destroy for MaxBipartiteMatchState {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaxBipartiteMatchState) { MaxBipartiteMatchState::dtor(this) }
}

impl MaxBipartiteMatchState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).right_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).left_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *const MatchMatrix) {
        (*this).graph_ = graph;
        vector_usize::__Cr_ctor_usize_usize_ref_ea1cd(
            &raw mut (*this).left_,
            MatchMatrix::LhsSize((*this).graph_),
            MaxBipartiteMatchState_kUnused_.p(),
        );
        vector_usize::__Cr_ctor_usize_usize_ref_ea1cd(
            &raw mut (*this).right_,
            MatchMatrix::RhsSize((*this).graph_),
            MaxBipartiteMatchState_kUnused_.p(),
        );
    }

    // Returns the edges of a maximal match, each in the form {left, right}.
    #[inline]
    pub unsafe fn Compute(ret: *mut vector_pair_usize_usize, this: *mut Self) {
        // 'seen' is used for path finding { 0: unseen, 1: seen }.
        let mut seen = vector_i8::new();
        let _seen = rt::guard(&raw mut seen);
        // Searches the residual flow graph for a path from each left node to
        // the sink in the residual flow graph, and if one is found, add flow
        // to the graph. It's okay to search through the left nodes once. The
        // edge from the implicit source node to each previously-visited left
        // node will have flow if that left node has any path to the sink
        // whatsoever. Subsequent augmentations can only add flow to the
        // network, and cannot take away that previous flow unit from the source.
        // Since the source-to-left edge can only carry one flow unit (or,
        // each element can be matched to only one matcher), there is no need
        // to visit the left nodes more than once looking for augmented paths.
        // The flow is known to be possible or impossible by looking at the
        // node once.
        let mut ilhs: usize = 0;
        while ilhs < MatchMatrix::LhsSize((*this).graph_) {
            if !IsTrue(*vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).left_, ilhs) == Self::kUnused) {
                {
                    rt::temp!(t_1, GTestLog);
                    GTestLog::ctor(
                        t_1.p(),
                        GTEST_FATAL,
                        c"../../third_party/googletest/src/googlemock/src/gmock-matchers.cc".as_ptr(),
                        150,
                    );
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        GTestLog::GetStream(t_1.live()),
                                        c"Condition left_[ilhs] == kUnused failed. ".as_ptr(),
                                    ),
                                    c"ilhs: ".as_ptr(),
                                ),
                                ilhs,
                            ),
                            c", left_[ilhs]: ".as_ptr(),
                        ),
                        *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).left_, ilhs),
                    )
                };
            }
            // 'seen' initialized to 'graph_->RhsSize()' copies of 0.
            vector_i8::assign(&raw mut seen, MatchMatrix::RhsSize((*this).graph_), &0);
            Self::TryAugment(this, ilhs, &raw mut seen);
            ilhs = ilhs.wrapping_add(1);
        }
        *ret = vector_pair_usize_usize::new();
        let _result = rt::guard(ret);
        let mut ilhs: usize = 0;
        while ilhs < vector_usize::__Cr_size_const_9a6d6(&raw const (*this).left_) {
            'next: {
                let irhs = *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).left_, ilhs);
                if irhs == Self::kUnused {
                    break 'next;
                }
                vector_pair_usize_usize::push_back(
                    ret,
                    &mut pair_usize_usize::__Cr_new_usize_ref_usize_ref_0_usize_ref_usize_ref_155_08dad(ilhs, irhs),
                );
            }
            ilhs = ilhs.wrapping_add(1);
        }
        _result.forget();
    }

    pub const kUnused: usize = usize::MAX;
}

pub static MaxBipartiteMatchState_kUnused_: rt::Const<usize> = rt::Const::new(MaxBipartiteMatchState::kUnused);

impl MaxBipartiteMatchState {
    // Perform a depth-first search from left node ilhs to the sink.  If a
    // path is found, flow is added to the network by linking the left and
    // right vector elements corresponding each segment of the path.
    // Returns true if a path to sink was found, which means that a unit of
    // flow was added to the network. The 'seen' vector elements correspond
    // to right nodes and are marked to eliminate cycles from the search.
    //
    // Left nodes will only be explored at most once because they
    // are accessible from at most one right node in the residual flow
    // graph.
    //
    // Note that left_[ilhs] is the only element of left_ that TryAugment will
    // potentially transition from kUnused to another value. Any other
    // left_ element holding kUnused before TryAugment will be holding it
    // when TryAugment returns.
    //
    #[inline]
    pub unsafe fn TryAugment(this: *mut Self, ilhs: usize, seen: *mut vector_i8) -> bool {
        let mut irhs: usize = 0;
        while irhs < MatchMatrix::RhsSize((*this).graph_) {
            'next: {
                if *vector_i8::op_index(seen, irhs) != 0 {
                    break 'next;
                }
                if !MatchMatrix::HasEdge((*this).graph_, ilhs, irhs) {
                    break 'next;
                }
                // There's an available edge from ilhs to irhs.
                *vector_i8::op_index(seen, irhs) = 1;
                // Next a search is performed to determine whether
                // this edge is a dead end or leads to the sink.
                //
                // right_[irhs] == kUnused means that there is residual flow from
                // right node irhs to the sink, so we can use that to finish this
                // flow path and return success.
                //
                // Otherwise there is residual flow to some ilhs. We push flow
                // along that path and call ourselves recursively to see if this
                // ultimately leads to sink.
                if *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).right_, irhs) == Self::kUnused
                    || Self::TryAugment(
                        this,
                        *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).right_, irhs),
                        seen,
                    )
                {
                    // Add flow from left_[ilhs] to right_[irhs].
                    *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).left_, ilhs) = irhs;
                    *vector_usize::__Cr_op_index_usize_9ebea(&raw mut (*this).right_, irhs) = ilhs;
                    return true;
                }
            }
            irhs = irhs.wrapping_add(1);
        }
        false
    }
}

pub unsafe fn FindMaxBipartiteMatching(ret: *mut vector_pair_usize_usize, g: *const MatchMatrix) {
    {
        rt::temp!(t_1, MaxBipartiteMatchState);
        MaxBipartiteMatchState::ctor(t_1.p(), g);
        MaxBipartiteMatchState::Compute(ret, t_1.live());
    }
}

pub unsafe fn LogElementMatcherPairVec(pairs: *const vector_pair_usize_usize, stream: *mut ostream) {
    let os: *mut ostream = stream;
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut sep: *const i8 = rt::EMPTY.as_ptr();
    let mut it = vector_pair_usize_usize::begin_const(pairs);
    while !{
        let a_2 = vector_pair_usize_usize::end_const(pairs);
        op_eq___wrap_iter_const_pair_usize_usize_ptr_ref(it, a_2)
    } {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, sep), c"\n  (".as_ptr()),
                                c"element #".as_ptr(),
                            ),
                            (*it.op_arrow()).first,
                        ),
                        c", ".as_ptr(),
                    ),
                    c"matcher #".as_ptr(),
                ),
                (*it.op_arrow()).second,
            ),
            c")".as_ptr(),
        );
        sep = c",".as_ptr();
        __wrap_iter_const_pair_usize_usize_ptr::op_inc(&raw mut it);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\n}".as_ptr());
}

impl MatchMatrix {
    pub unsafe fn NextGraph(this: *mut Self) -> bool {
        let mut ilhs: usize = 0;
        while ilhs < Self::LhsSize(this) {
            let mut irhs: usize = 0;
            while irhs < Self::RhsSize(this) {
                let b: *mut i8 = vector_i8::op_index(&raw mut (*this).matched_, Self::SpaceIndex(this, ilhs, irhs));
                if *b == 0 {
                    *b = 1;
                    return true;
                }
                *b = 0;
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
        false
    }

    pub unsafe fn Randomize(this: *mut Self) {
        let mut ilhs: usize = 0;
        while ilhs < Self::LhsSize(this) {
            let mut irhs: usize = 0;
            while irhs < Self::RhsSize(this) {
                let b: *mut i8 = vector_i8::op_index(&raw mut (*this).matched_, Self::SpaceIndex(this, ilhs, irhs));
                *b = (rand() & 1) as i8;
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
    }

    pub unsafe fn DebugString(ret: *mut string, this: *const Self) {
        rt::large!(ss, stringstream);
        stringstream::ctor(ss);
        let _ss = rt::guard(ss);
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut i: usize = 0;
        while i < Self::LhsSize(this) {
            op_shl_char_traits_i8_i8_ptr((ss as *mut u8).add(16) as *mut ostream, sep);
            let mut j: usize = 0;
            while j < Self::RhsSize(this) {
                ostream::op_shl_bool((ss as *mut u8).add(16) as *mut ostream, Self::HasEdge(this, i, j));
                j = j.wrapping_add(1);
            }
            sep = c";".as_ptr();
            i = i.wrapping_add(1);
        }
        stringstream::str__const(ret, ss);
    }
}

impl UnorderedElementsAreMatcherImplBase {
    pub unsafe fn DescribeToImpl(this: *const Self, os: *mut ostream) {
        match Self::match_flags(this) {
            UnorderedMatcherRequire::ExactMatch => {
                if vector_b99f::empty(&raw const (*this).matcher_describers_) {
                    op_shl_char_traits_i8_i8_ptr(os, c"is empty".as_ptr());
                    return;
                }
                if vector_b99f::size(&raw const (*this).matcher_describers_) == 1 {
                    {
                        rt::temp!(t_1, Message);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(op_shl_char_traits_i8_i8_ptr(os, c"has ".as_ptr()), {
                                Self::Elements(t_1.p(), 1);
                                t_1.live()
                            }),
                            c" and that element ".as_ptr(),
                        )
                    };
                    let this_2 = *vector_b99f::op_index(&raw const (*this).matcher_describers_, 0);
                    ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
                    return;
                }
                {
                    rt::temp!(t_3, Message);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl(op_shl_char_traits_i8_i8_ptr(os, c"has ".as_ptr()), {
                            Self::Elements(t_3.p(), vector_b99f::size(&raw const (*this).matcher_describers_));
                            t_3.live()
                        }),
                        c" and there exists some permutation of elements such that:\n".as_ptr(),
                    )
                };
            }
            UnorderedMatcherRequire::Superset => {
                op_shl_char_traits_i8_i8_ptr(
                    os,
                    c"a surjection from elements to requirements exists such that:\n".as_ptr(),
                );
            }
            UnorderedMatcherRequire::Subset => {
                op_shl_char_traits_i8_i8_ptr(
                    os,
                    c"an injection from elements to requirements exists such that:\n".as_ptr(),
                );
            }
            _ => {}
        }
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut i: usize = 0;
        while i != vector_b99f::size(&raw const (*this).matcher_describers_) {
            op_shl_char_traits_i8_i8_ptr(os, sep);
            if Self::match_flags(this) as i32 == UnorderedMatcherRequire::ExactMatch as i32 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c" - element #".as_ptr()), i),
                    c" ".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c" - an element ".as_ptr());
            }
            let this_4 = *vector_b99f::op_index(&raw const (*this).matcher_describers_, i);
            ((**(this_4 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_4, os);
            if Self::match_flags(this) as i32 == UnorderedMatcherRequire::ExactMatch as i32 {
                sep = c", and\n".as_ptr();
            } else {
                sep = c"\n".as_ptr();
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn DescribeNegationToImpl(this: *const Self, os: *mut ostream) {
        match Self::match_flags(this) {
            UnorderedMatcherRequire::ExactMatch => {
                if vector_b99f::empty(&raw const (*this).matcher_describers_) {
                    op_shl_char_traits_i8_i8_ptr(os, c"isn't empty".as_ptr());
                    return;
                }
                if vector_b99f::size(&raw const (*this).matcher_describers_) == 1 {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_2, Message);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl(op_shl_char_traits_i8_i8_ptr(os, c"doesn't have ".as_ptr()), {
                                        Self::Elements(t_1.p(), 1);
                                        t_1.live()
                                    }),
                                    c", or has ".as_ptr(),
                                ),
                                {
                                    Self::Elements(t_2.p(), 1);
                                    t_2.live()
                                },
                            ),
                            c" that ".as_ptr(),
                        )
                    };
                    let this_3 = *vector_b99f::op_index(&raw const (*this).matcher_describers_, 0);
                    ((**(this_3 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_3, os);
                    return;
                }
                {
                    rt::temp!(t_4, Message);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl(op_shl_char_traits_i8_i8_ptr(os, c"doesn't have ".as_ptr()), {
                            Self::Elements(t_4.p(), vector_b99f::size(&raw const (*this).matcher_describers_));
                            t_4.live()
                        }),
                        c", or there exists no permutation of elements such that:\n".as_ptr(),
                    )
                };
            }
            UnorderedMatcherRequire::Superset => {
                op_shl_char_traits_i8_i8_ptr(
                    os,
                    c"no surjection from elements to requirements exists such that:\n".as_ptr(),
                );
            }
            UnorderedMatcherRequire::Subset => {
                op_shl_char_traits_i8_i8_ptr(
                    os,
                    c"no injection from elements to requirements exists such that:\n".as_ptr(),
                );
            }
            _ => {}
        }
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut i: usize = 0;
        while i != vector_b99f::size(&raw const (*this).matcher_describers_) {
            op_shl_char_traits_i8_i8_ptr(os, sep);
            if Self::match_flags(this) as i32 == UnorderedMatcherRequire::ExactMatch as i32 {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c" - element #".as_ptr()), i),
                    c" ".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c" - an element ".as_ptr());
            }
            let this_5 = *vector_b99f::op_index(&raw const (*this).matcher_describers_, i);
            ((**(this_5 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_5, os);
            if Self::match_flags(this) as i32 == UnorderedMatcherRequire::ExactMatch as i32 {
                sep = c", and\n".as_ptr();
            } else {
                sep = c"\n".as_ptr();
            }
            i = i.wrapping_add(1);
        }
    }

    // Checks that all matchers match at least one element, and that all
    // elements match at least one matcher. This enables faster matching
    // and better error reporting.
    // Returns false, writing an explanation to 'listener', if and only
    // if the success criteria are not met.
    pub unsafe fn VerifyMatchMatrix(
        this: *const Self,
        element_printouts: *const vector_string,
        matrix: *const MatchMatrix,
        listener: *mut MatchResultListener,
    ) -> bool {
        if MatchMatrix::LhsSize(matrix) == 0 && MatchMatrix::RhsSize(matrix) == 0 {
            return true;
        }
        let is_exact_match_with_size_discrepency: bool = Self::match_flags(this) as i32
            == UnorderedMatcherRequire::ExactMatch as i32
            && MatchMatrix::LhsSize(matrix) != MatchMatrix::RhsSize(matrix);
        if is_exact_match_with_size_discrepency {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container. Otherwise we just need to show
            // how many elements there actually are.
            if MatchMatrix::LhsSize(matrix) != 0 && MatchResultListener::IsInterested(listener) {
                {
                    rt::temp!(t_1, Message);
                    MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_450f9(
                        MatchResultListener::op_shl_Message(
                            MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_1f5af(
                                listener,
                                c"which has ".as_ptr() as *const [i8; 11],
                            ),
                            {
                                Self::Elements(t_1.p(), MatchMatrix::LhsSize(matrix));
                                t_1.live()
                            },
                        ),
                        c"\n".as_ptr() as *const [i8; 2],
                    )
                };
            }
        }
        let mut result: bool = !is_exact_match_with_size_discrepency;
        let mut element_matched = rt::room!(vector_i8);
        vector_i8::ctor_i8_ref(&raw mut element_matched, MatchMatrix::LhsSize(matrix), &0);
        let _element_matched = rt::guard(&raw mut element_matched);
        let mut matcher_matched = rt::room!(vector_i8);
        vector_i8::ctor_i8_ref(&raw mut matcher_matched, MatchMatrix::RhsSize(matrix), &0);
        let _matcher_matched = rt::guard(&raw mut matcher_matched);
        let mut ilhs: usize = 0;
        while ilhs < MatchMatrix::LhsSize(matrix) {
            let mut irhs: usize = 0;
            while irhs < MatchMatrix::RhsSize(matrix) {
                let matched = MatchMatrix::HasEdge(matrix, ilhs, irhs) as i8;
                *vector_i8::op_index(&raw mut element_matched, ilhs) |= matched;
                *vector_i8::op_index(&raw mut matcher_matched, irhs) |= matched;
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
        if (Self::match_flags(this) as i32 & UnorderedMatcherRequire::Superset as i32) != 0 {
            let mut sep: *const i8 = c"where the following matchers don't match any elements:\n".as_ptr();
            let mut mi: usize = 0;
            while mi < vector_i8::size(&raw const matcher_matched) {
                'next: {
                    if *vector_i8::op_index(&raw mut matcher_matched, mi) != 0 {
                        break 'next;
                    }
                    result = false;
                    if MatchResultListener::IsInterested(listener) {
                        MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_75504(
                            MatchResultListener::op_shl_usize(
                                MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_c8f4a(
                                    MatchResultListener::op_shl_const_i8_ptr(listener, &raw const sep),
                                    c"matcher #".as_ptr() as *const [i8; 10],
                                ),
                                &raw const mi,
                            ),
                            c": ".as_ptr() as *const [i8; 3],
                        );
                        let this_2 = *vector_b99f::op_index(&raw const (*this).matcher_describers_, mi);
                        ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(
                            this_2,
                            MatchResultListener::stream(listener),
                        );
                        sep = c",\n".as_ptr();
                    }
                }
                mi = mi.wrapping_add(1);
            }
        }
        if (Self::match_flags(this) as i32 & UnorderedMatcherRequire::Subset as i32) != 0 {
            let mut sep: *const i8 = c"where the following elements don't match any matchers:\n".as_ptr();
            let mut outer_sep: *const i8 = rt::EMPTY.as_ptr();
            if !result {
                outer_sep = c"\nand ".as_ptr();
            }
            let mut ei: usize = 0;
            while ei < vector_i8::size(&raw const element_matched) {
                'next: {
                    if *vector_i8::op_index(&raw mut element_matched, ei) != 0 {
                        break 'next;
                    }
                    result = false;
                    if MatchResultListener::IsInterested(listener) {
                        MatchResultListener::op_shl_string(
                            MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_75504(
                                MatchResultListener::op_shl_usize(
                                    MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_c8f4a(
                                        MatchResultListener::op_shl_const_i8_ptr(
                                            MatchResultListener::op_shl_const_i8_ptr(listener, &raw const outer_sep),
                                            &raw const sep,
                                        ),
                                        c"element #".as_ptr() as *const [i8; 10],
                                    ),
                                    &raw const ei,
                                ),
                                c": ".as_ptr() as *const [i8; 3],
                            ),
                            vector_string::__Cr_op_index_usize_const_b1690(element_printouts, ei),
                        );
                        sep = c",\n".as_ptr();
                        outer_sep = rt::EMPTY.as_ptr();
                    }
                }
                ei = ei.wrapping_add(1);
            }
        }
        result
    }

    pub unsafe fn FindPairing(
        this: *const Self,
        matrix: *const MatchMatrix,
        listener: *mut MatchResultListener,
    ) -> bool {
        let mut matches = rt::room!(vector_pair_usize_usize);
        FindMaxBipartiteMatching(&raw mut matches, matrix);
        let _matches = rt::guard(&raw mut matches);
        let max_flow = vector_pair_usize_usize::size(&raw const matches);
        if (Self::match_flags(this) as i32 & UnorderedMatcherRequire::Superset as i32) != 0
            && max_flow < MatchMatrix::RhsSize(matrix)
        {
            if MatchResultListener::IsInterested(listener) {
                MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_a9fe8(MatchResultListener::op_shl_usize(MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_68e39(MatchResultListener::op_shl_usize(MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_5bf54(listener, c"where no permutation of the elements can satisfy all matchers, and the closest match is ".as_ptr() as *const [i8; 89]), &raw const max_flow), c" of ".as_ptr() as *const [i8; 5]), &MatchMatrix::RhsSize(matrix)), c" matchers with the pairings:\n".as_ptr() as *const [i8; 30]);
                LogElementMatcherPairVec(&raw const matches, MatchResultListener::stream(listener));
            }
            return false;
        }
        if (Self::match_flags(this) as i32 & UnorderedMatcherRequire::Subset as i32) != 0
            && max_flow < MatchMatrix::LhsSize(matrix)
        {
            if MatchResultListener::IsInterested(listener) {
                MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_a9fe8(
                    MatchResultListener::op_shl_usize(
                        MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_68e39(
                            MatchResultListener::op_shl_usize(
                                MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_36615(
                                    listener,
                                    c"where not all elements can be matched, and the closest match is ".as_ptr()
                                        as *const [i8; 65],
                                ),
                                &raw const max_flow,
                            ),
                            c" of ".as_ptr() as *const [i8; 5],
                        ),
                        &MatchMatrix::RhsSize(matrix),
                    ),
                    c" matchers with the pairings:\n".as_ptr() as *const [i8; 30],
                );
                LogElementMatcherPairVec(&raw const matches, MatchResultListener::stream(listener));
            }
            return false;
        }
        if vector_pair_usize_usize::size(&raw const matches) > 1 {
            if MatchResultListener::IsInterested(listener) {
                let mut sep: *const i8 = c"where:\n".as_ptr();
                let mut mi: usize = 0;
                while mi < vector_pair_usize_usize::size(&raw const matches) {
                    MatchResultListener::op_shl_usize(
                        MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_ebd77(
                            MatchResultListener::op_shl_usize(
                                MatchResultListener::testing_op_shl_i8_array_i8_array_ref_84_3b1f0(
                                    MatchResultListener::op_shl_const_i8_ptr(listener, &raw const sep),
                                    c" - element #".as_ptr() as *const [i8; 13],
                                ),
                                &raw const (*vector_pair_usize_usize::op_index(&raw mut matches, mi)).first,
                            ),
                            c" is matched by matcher #".as_ptr() as *const [i8; 25],
                        ),
                        &raw const (*vector_pair_usize_usize::op_index(&raw mut matches, mi)).second,
                    );
                    sep = c",\n".as_ptr();
                    mi = mi.wrapping_add(1);
                }
            }
        }
        true
    }
}
