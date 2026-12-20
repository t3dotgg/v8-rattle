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
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{CharTraitsI8, add_str, add_str_copy, add_str_string, string};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorUsizePairUsize, vector};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatchMatrix, UnorderedElementsAreMatcherImplBase, UnorderedMatcherRequire,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{
    convert_identifier_name_to_words, join_as_key_value_tuple,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, MatcherDescriberInterface,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, print_message};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTestLog, GTestLogSeverity};
use crate::third_party::googletest::src::googletest::src::gtest::is_true;
use rt::offset_of;

pub unsafe fn format_matcher_description(
    ret: *mut string,
    negation: bool,
    matcher_name: *const i8,
    param_names: *const vector<*const i8, allocator<*const i8>>,
    param_values: *const vector<string, allocator<string>>,
) {
    rt::object!(string, result = convert_identifier_name_to_words(matcher_name));
    if !vector::<string, allocator<string>>::empty(param_values) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(t_2.p(), c" ".as_ptr(), {
                join_as_key_value_tuple(t.p(), param_names, param_values);
                t.live()
            });
            string::add_assign(result, t_2.live());
        }
    }
    {
        rt::temp!(t, string);
        if negation {
            add_str_copy(t.p(), c"not (".as_ptr(), result);
            add_str_string(ret, t.live(), c")".as_ptr());
        } else {
            *ret = string::new_copy(result);
        }
    }
}

/// find_max_bipartite_matching and its helper class.
///
/// Uses the well-known Ford-Fulkerson max flow method to find a maximum
/// bipartite matching. Flow is considered to be from left to right.
/// There is an implicit source node that is connected to all of the left
/// nodes, and an implicit sink node that is connected to all of the
/// right nodes. All edges have unit capacity.
///
/// Neither the flow graph nor the residual flow graph are represented
/// explicitly. Instead, they are implied by the information in 'graph' and
/// a vector<int> called 'left_' whose elements are initialized to the
/// value UNUSED. This represents the initial state of the algorithm,
/// where the flow graph is empty, and the residual flow graph has the
/// following edges:
///   - An edge from source to each left node
///   - An edge from each right node to sink
///   - An edge from each left node to each right node, if the
///     corresponding edge exists in 'graph'.
///
/// When the try_augment() method adds a flow, it sets left[l] = r for some
/// nodes l and r. This induces the following changes:
///   - The edges (source, l), (l, r), and (r, sink) are added to the
///     flow graph.
///   - The same three edges are removed from the residual flow graph.
///   - The reverse edges (l, source), (r, l), and (sink, r) are added
///     to the residual flow graph, which is a directional graph
///     representing unused flow capacity.
///
/// When the method augments a flow (moving left[l] from some r1 to some
/// other r2), this can be thought of as "undoing" the above steps with
/// respect to r1 and "redoing" them with respect to r2.
///
/// It bears repeating that the flow graph and residual flow graph are
/// never represented explicitly, but can be derived by looking at the
/// information in 'graph' and in left.
///
/// As an optimization, there is a second vector<int> called right which
/// does not provide any new information. Instead, it enables more
/// efficient queries about edges entering or leaving the right-side nodes
/// of the flow or residual flow graphs. The following invariants are
/// maintained:
///
/// left[l] == UNUSED or right[left[l]] == l
/// right[r] == UNUSED or left[right[r]] == r
///
/// . [ source ]                                        .
/// .   |||                                             .
/// .   |||                                             .
/// .   ||\--> left[0]=1  ---\    right[0]=-1 ----\     .
/// .   ||                   |                    |     .
/// .   |\---> left[1]=-1    \--> right[1]=0  ---\|     .
/// .   |                                        ||     .
/// .   \----> left[2]=2  ------> right[2]=2  --\||     .
/// .                                           |||     .
/// .         elements           matchers       vvv     .
/// .                                         [ sink ]  .
///
/// See Also:
///   [1] Cormen, et al (2001). "Section 26.2: The Ford-Fulkerson method".
///       "Introduction to Algorithms (Second ed.)", pp. 651-664.
///   [2] "Ford-Fulkerson algorithm", Wikipedia,
///       'https://en.wikipedia.org/wiki/Ford%E2%80%93Fulkerson_algorithm'
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxBipartiteMatchState {
    /// not owned
    pub graph: *const MatchMatrix,
    /// Each element of the left vector represents a left hand side node
    /// (i.e. an element) and each element of right is a right hand side
    /// node (i.e. a matcher). The values in the left vector indicate
    /// outflow from that node to a node on the right side. The values
    /// in the right indicate inflow, and specify which left node is
    /// feeding that right node, if any. For example, left[3] == 1 means
    /// there's a flow from element #3 to matcher #1. Such a flow would also
    /// be redundantly represented in the right vector as right[1] == 3.
    /// Elements of left and right are either UNUSED or mutually
    /// referent. Mutually referent means that left[right[i]] = i and
    /// right[left[i]] = i.
    pub left: vector<usize, allocator<usize>>,
    pub right: vector<usize, allocator<usize>>,
}

impl MaxBipartiteMatchState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).right);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).left);
    }

    #[inline]
    pub unsafe fn new(graph: *const MatchMatrix) -> Self {
        let mut this = Self {
            graph,
            left: rt::room!(vector<usize, allocator<usize>>),
            right: rt::room!(vector<usize, allocator<usize>>),
        };
        this.left =
            vector::<usize, allocator<usize>>::with_n_and_x(MatchMatrix::lhs_size(this.graph), UNUSED_STATIC.p());
        this.right =
            vector::<usize, allocator<usize>>::with_n_and_x(MatchMatrix::rhs_size(this.graph), UNUSED_STATIC.p());
        this
    }

    /// Returns the edges of a maximal match, each in the form {left, right}.
    #[inline]
    pub unsafe fn compute(ret: *mut VectorUsizePairUsize, this: *mut Self) {
        // 'seen' is used for path finding { 0: unseen, 1: seen }.
        rt::scoped!(vector<i8, allocator<i8>>, seen = vector::<i8, allocator<i8>>::new());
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
        while ilhs < MatchMatrix::lhs_size((*this).graph) {
            // Reset the path-marking vector and try to find a path from
            // source to sink starting at the left[ilhs] node.
            if !is_true(*vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).left, ilhs) == Self::UNUSED) {
                {
                    rt::temp!(t, GTestLog);
                    GTestLog::construct(
                        t.p(),
                        GTestLogSeverity::GTEST_FATAL,
                        c"../../third_party/googletest/src/googlemock/src/gmock-matchers.cc".as_ptr(),
                        150,
                    );
                    ostream::shl_usize(
                        print_str(
                            ostream::shl_usize(
                                print_str(
                                    print_str(
                                        GTestLog::get_stream(t.live()),
                                        c"Condition left_[ilhs] == kUnused failed. ".as_ptr(),
                                    ),
                                    c"ilhs: ".as_ptr(),
                                ),
                                ilhs,
                            ),
                            c", left_[ilhs]: ".as_ptr(),
                        ),
                        *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).left, ilhs),
                    );
                }
            }
            // 'seen' initialized to 'graph_->rhs_size()' copies of 0.
            vector::<i8, allocator<i8>>::assign_usize(&raw mut seen, MatchMatrix::rhs_size((*this).graph), &0);
            Self::try_augment(this, ilhs, &raw mut seen);
            ilhs += 1;
        }
        *ret = VectorUsizePairUsize::new();
        let _result = rt::guard(ret);
        let mut ilhs: usize = 0;
        while ilhs < vector::<usize, allocator<usize>>::size(&raw const (*this).left) {
            'next: {
                let irhs = *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).left, ilhs);
                if irhs == Self::UNUSED {
                    break 'next;
                }
                VectorUsizePairUsize::push_back_move(ret, pair::<usize, usize>::with_u1(ilhs, irhs));
            }
            ilhs = ilhs.wrapping_add(1);
        }
        core::mem::forget(_result);
    }

    pub const UNUSED: usize = usize::MAX;
}

pub static UNUSED_STATIC: rt::Const<usize> = rt::Const::new(MaxBipartiteMatchState::UNUSED);

impl MaxBipartiteMatchState {
    /// Perform a depth-first search from left node ilhs to the sink.  If a
    /// path is found, flow is added to the network by linking the left and
    /// right vector elements corresponding each segment of the path.
    /// Returns true if a path to sink was found, which means that a unit of
    /// flow was added to the network. The 'seen' vector elements correspond
    /// to right nodes and are marked to eliminate cycles from the search.
    ///
    /// Left nodes will only be explored at most once because they
    /// are accessible from at most one right node in the residual flow
    /// graph.
    ///
    /// Note that left[ilhs] is the only element of left that try_augment will
    /// potentially transition from UNUSED to another value. Any other
    /// left element holding UNUSED before try_augment will be holding it
    /// when try_augment returns.
    #[inline]
    pub unsafe fn try_augment(this: *mut Self, ilhs: usize, seen: *mut vector<i8, allocator<i8>>) -> bool {
        let mut irhs: usize = 0;
        while irhs < MatchMatrix::rhs_size((*this).graph) {
            'next: {
                if *vector::<i8, allocator<i8>>::index_mut(seen, irhs) != 0 {
                    break 'next;
                }
                if !MatchMatrix::has_edge((*this).graph, ilhs, irhs) {
                    break 'next;
                }
                // There's an available edge from ilhs to irhs.
                *vector::<i8, allocator<i8>>::index_mut(seen, irhs) = 1;
                // Next a search is performed to determine whether
                // this edge is a dead end or leads to the sink.
                //
                // right[irhs] == UNUSED means that there is residual flow from
                // right node irhs to the sink, so we can use that to finish this
                // flow path and return success.
                //
                // Otherwise there is residual flow to some ilhs. We push flow
                // along that path and call ourselves recursively to see if this
                // ultimately leads to sink.
                if *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).right, irhs) == Self::UNUSED
                    || Self::try_augment(
                        this,
                        *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).right, irhs),
                        seen,
                    )
                {
                    // Add flow from left[ilhs] to right[irhs].
                    *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).left, ilhs) = irhs;
                    *vector::<usize, allocator<usize>>::index_mut(&raw mut (*this).right, irhs) = ilhs;
                    return true;
                }
            }
            irhs += 1;
        }
        false
    }
}

impl rt::Destroy for MaxBipartiteMatchState {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaxBipartiteMatchState) { MaxBipartiteMatchState::destroy(this) }
}

pub unsafe fn find_max_bipartite_matching(ret: *mut VectorUsizePairUsize, g: *const MatchMatrix) {
    MaxBipartiteMatchState::compute(ret, &mut rt::scoped(MaxBipartiteMatchState::new(g)).0);
}

pub unsafe fn log_element_matcher_pair_vec(pairs: *const VectorUsizePairUsize, stream: *mut ostream) {
    let os = stream;
    print_str(os, c"{".as_ptr());
    let mut sep: *const i8 = rt::EMPTY.as_ptr();
    let mut it = VectorUsizePairUsize::begin(pairs);
    while !eq_wrap_iter_wrap_iter::<pair<usize, usize>>(it, VectorUsizePairUsize::end(pairs)) {
        print_str(
            ostream::shl_usize(
                print_str(
                    print_str(
                        ostream::shl_usize(
                            print_str(print_str(print_str(os, sep), c"\n  (".as_ptr()), c"element #".as_ptr()),
                            (*it.arrow()).first,
                        ),
                        c", ".as_ptr(),
                    ),
                    c"matcher #".as_ptr(),
                ),
                (*it.arrow()).second,
            ),
            c")".as_ptr(),
        );
        sep = c",".as_ptr();
        __wrap_iter::<*const pair<usize, usize>>::inc(&raw mut it);
    }
    print_str(os, c"\n}".as_ptr());
}

impl MatchMatrix {
    /// Treating the connectivity matrix as a (lhs_size()*rhs_size())-bit number,
    /// adds 1 to that number; returns false if incrementing the graph left it
    /// empty.
    pub unsafe fn next_graph(this: *mut Self) -> bool {
        let mut ilhs: usize = 0;
        while ilhs < Self::lhs_size(this) {
            let mut irhs: usize = 0;
            while irhs < Self::rhs_size(this) {
                let b = vector::<i8, allocator<i8>>::index_mut(
                    &raw mut (*this).matched,
                    Self::space_index(this, ilhs, irhs),
                );
                if *b == 0 {
                    *b = 1;
                    return true;
                }
                *b = 0;
                irhs += 1;
            }
            ilhs += 1;
        }
        false
    }

    pub unsafe fn randomize(this: *mut Self) {
        let mut ilhs: usize = 0;
        while ilhs < Self::lhs_size(this) {
            let mut irhs: usize = 0;
            while irhs < Self::rhs_size(this) {
                let b = vector::<i8, allocator<i8>>::index_mut(
                    &raw mut (*this).matched,
                    Self::space_index(this, ilhs, irhs),
                );
                *b = (rand() & 1) as i8; // NOLINT
                irhs += 1;
            }
            ilhs += 1;
        }
    }

    pub unsafe fn debug_string(ret: *mut string, this: *const Self) {
        rt::object!(ss = stringstream::construct());
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut i: usize = 0;
        while i < Self::lhs_size(this) {
            print_str((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, sep);
            let mut j: usize = 0;
            while j < Self::rhs_size(this) {
                ostream::shl_bool(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    Self::has_edge(this, i, j),
                );
                j += 1;
            }
            sep = c";".as_ptr();
            i += 1;
        }
        stringstream::str(ret, ss);
    }
}

impl UnorderedElementsAreMatcherImplBase {
    /// Describes this unordered_elements_are matcher.
    pub unsafe fn describe_to_impl(this: *const Self, os: *mut ostream) {
        match Self::match_flags(this) {
            UnorderedMatcherRequire::EXACT_MATCH => {
                if vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::empty(
                    &raw const (*this).matcher_describers,
                ) {
                    print_str(os, c"is empty".as_ptr());
                    return;
                }
                if vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::size(
                    &raw const (*this).matcher_describers,
                ) == 1
                {
                    {
                        rt::temp!(t, Message);
                        print_str(
                            print_message(print_str(os, c"has ".as_ptr()), {
                                Self::elements(t.p(), 1);
                                t.live()
                            }),
                            c" and that element ".as_ptr(),
                        );
                    }
                    MatcherDescriberInterface::describe_to(
                        *vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::index(
                            &raw const (*this).matcher_describers,
                            0,
                        ),
                        os,
                    );
                    return;
                }
                {
                    rt::temp!(t, Message);
                    print_str(
                        print_message(print_str(os, c"has ".as_ptr()), {
                            Self::elements(t.p(), vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::size(&raw const (*this).matcher_describers));
                            t.live()
                        }),
                        c" and there exists some permutation of elements such that:\n".as_ptr(),
                    );
                }
            }
            UnorderedMatcherRequire::SUPERSET => {
                print_str(os, c"a surjection from elements to requirements exists such that:\n".as_ptr());
            }
            UnorderedMatcherRequire::SUBSET => {
                print_str(os, c"an injection from elements to requirements exists such that:\n".as_ptr());
            }
            _ => {}
        }
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut i: usize = 0;
        while i
            != vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::size(
                &raw const (*this).matcher_describers,
            )
        {
            print_str(os, sep);
            if Self::match_flags(this) == UnorderedMatcherRequire::EXACT_MATCH {
                print_str(ostream::shl_usize(print_str(os, c" - element #".as_ptr()), i), c" ".as_ptr());
            } else {
                print_str(os, c" - an element ".as_ptr());
            }
            MatcherDescriberInterface::describe_to(
                *vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::index(
                    &raw const (*this).matcher_describers,
                    i,
                ),
                os,
            );
            if Self::match_flags(this) == UnorderedMatcherRequire::EXACT_MATCH {
                sep = c", and\n".as_ptr();
            } else {
                sep = c"\n".as_ptr();
            }
            i = i.wrapping_add(1);
        }
    }

    /// Describes the negation of this unordered_elements_are matcher.
    pub unsafe fn describe_negation_to_impl(this: *const Self, os: *mut ostream) {
        match Self::match_flags(this) {
            UnorderedMatcherRequire::EXACT_MATCH => {
                if vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::empty(
                    &raw const (*this).matcher_describers,
                ) {
                    print_str(os, c"isn't empty".as_ptr());
                    return;
                }
                if vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::size(
                    &raw const (*this).matcher_describers,
                ) == 1
                {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, Message);
                        print_str(
                            print_message(
                                print_str(
                                    print_message(print_str(os, c"doesn't have ".as_ptr()), {
                                        Self::elements(t.p(), 1);
                                        t.live()
                                    }),
                                    c", or has ".as_ptr(),
                                ),
                                {
                                    Self::elements(t_2.p(), 1);
                                    t_2.live()
                                },
                            ),
                            c" that ".as_ptr(),
                        );
                    }
                    MatcherDescriberInterface::dyn_describe_negation_to(
                        *vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::index(
                            &raw const (*this).matcher_describers,
                            0,
                        ),
                        os,
                    );
                    return;
                }
                {
                    rt::temp!(t, Message);
                    print_str(
                        print_message(print_str(os, c"doesn't have ".as_ptr()), {
                            Self::elements(t.p(), vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::size(&raw const (*this).matcher_describers));
                            t.live()
                        }),
                        c", or there exists no permutation of elements such that:\n".as_ptr(),
                    );
                }
            }
            UnorderedMatcherRequire::SUPERSET => {
                print_str(os, c"no surjection from elements to requirements exists such that:\n".as_ptr());
            }
            UnorderedMatcherRequire::SUBSET => {
                print_str(os, c"no injection from elements to requirements exists such that:\n".as_ptr());
            }
            _ => {}
        }
        let mut sep: *const i8 = rt::EMPTY.as_ptr();
        let mut i: usize = 0;
        while i
            != vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::size(
                &raw const (*this).matcher_describers,
            )
        {
            print_str(os, sep);
            if Self::match_flags(this) == UnorderedMatcherRequire::EXACT_MATCH {
                print_str(ostream::shl_usize(print_str(os, c" - element #".as_ptr()), i), c" ".as_ptr());
            } else {
                print_str(os, c" - an element ".as_ptr());
            }
            MatcherDescriberInterface::describe_to(
                *vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::index(
                    &raw const (*this).matcher_describers,
                    i,
                ),
                os,
            );
            if Self::match_flags(this) == UnorderedMatcherRequire::EXACT_MATCH {
                sep = c", and\n".as_ptr();
            } else {
                sep = c"\n".as_ptr();
            }
            i = i.wrapping_add(1);
        }
    }

    /// Checks that all matchers match at least one element, and that all
    /// elements match at least one matcher. This enables faster matching
    /// and better error reporting.
    /// Returns false, writing an explanation to 'listener', if and only
    /// if the success criteria are not met.
    pub unsafe fn verify_match_matrix(
        this: *const Self,
        element_printouts: *const vector<string, allocator<string>>,
        matrix: *const MatchMatrix,
        listener: *mut MatchResultListener,
    ) -> bool {
        if MatchMatrix::lhs_size(matrix) == 0 && MatchMatrix::rhs_size(matrix) == 0 {
            return true;
        }
        let is_exact_match_with_size_discrepency = Self::match_flags(this) == UnorderedMatcherRequire::EXACT_MATCH
            && MatchMatrix::lhs_size(matrix) != MatchMatrix::rhs_size(matrix);
        if is_exact_match_with_size_discrepency {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container. Otherwise we just need to show
            // how many elements there actually are.
            if MatchMatrix::lhs_size(matrix) != 0 && MatchResultListener::is_interested(listener) {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_i8::<2>(
                        MatchResultListener::shl_2::<Message>(
                            MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                            {
                                Self::elements(t.p(), MatchMatrix::lhs_size(matrix));
                                t.live()
                            },
                        ),
                        rt::literal(b"\n\0"),
                    );
                }
            }
        }
        let mut result = !is_exact_match_with_size_discrepency;
        rt::scoped!(vector<i8, allocator<i8>>, element_matched = vector::<i8, allocator<i8>>::with_n_and_x_2(MatchMatrix::lhs_size(matrix), &0));
        rt::scoped!(vector<i8, allocator<i8>>, matcher_matched = vector::<i8, allocator<i8>>::with_n_and_x_2(MatchMatrix::rhs_size(matrix), &0));
        let mut ilhs: usize = 0;
        while ilhs < MatchMatrix::lhs_size(matrix) {
            let mut irhs: usize = 0;
            while irhs < MatchMatrix::rhs_size(matrix) {
                let matched = MatchMatrix::has_edge(matrix, ilhs, irhs) as i8;
                *vector::<i8, allocator<i8>>::index_mut(&raw mut element_matched, ilhs) |= matched;
                *vector::<i8, allocator<i8>>::index_mut(&raw mut matcher_matched, irhs) |= matched;
                irhs += 1;
            }
            ilhs += 1;
        }
        if (Self::match_flags(this) & UnorderedMatcherRequire::SUPERSET) as i32 != 0 {
            let mut sep: *const i8 = c"where the following matchers don't match any elements:\n".as_ptr();
            let mut mi: usize = 0;
            while mi < vector::<i8, allocator<i8>>::size(&raw const matcher_matched) {
                'next: {
                    if *vector::<i8, allocator<i8>>::index_mut(&raw mut matcher_matched, mi) != 0 {
                        break 'next;
                    }
                    result = false;
                    if MatchResultListener::is_interested(listener) {
                        MatchResultListener::shl_i8::<3>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<10>(
                                    MatchResultListener::shl_3::<*const i8, CharTraitsI8>(listener, &raw const sep),
                                    rt::literal(b"matcher #\0"),
                                ),
                                &raw const mi,
                            ),
                            rt::literal(b": \0"),
                        );
                        MatcherDescriberInterface::describe_to(*vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::index(&raw const (*this).matcher_describers, mi), MatchResultListener::stream(listener));
                        sep = c",\n".as_ptr();
                    }
                }
                mi = mi.wrapping_add(1);
            }
        }
        if (Self::match_flags(this) & UnorderedMatcherRequire::SUBSET) as i32 != 0 {
            let mut sep: *const i8 = c"where the following elements don't match any matchers:\n".as_ptr();
            let mut outer_sep: *const i8 = rt::EMPTY.as_ptr();
            if !result {
                outer_sep = c"\nand ".as_ptr();
            }
            let mut ei: usize = 0;
            while ei < vector::<i8, allocator<i8>>::size(&raw const element_matched) {
                'next: {
                    if *vector::<i8, allocator<i8>>::index_mut(&raw mut element_matched, ei) != 0 {
                        break 'next;
                    }
                    result = false;
                    if MatchResultListener::is_interested(listener) {
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<10>(
                                        MatchResultListener::shl_3::<*const i8, CharTraitsI8>(
                                            MatchResultListener::shl_3::<*const i8, CharTraitsI8>(
                                                listener,
                                                &raw const outer_sep,
                                            ),
                                            &raw const sep,
                                        ),
                                        rt::literal(b"element #\0"),
                                    ),
                                    &raw const ei,
                                ),
                                rt::literal(b": \0"),
                            ),
                            vector::<string, allocator<string>>::index(element_printouts, ei),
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

    pub unsafe fn find_pairing(
        this: *const Self,
        matrix: *const MatchMatrix,
        listener: *mut MatchResultListener,
    ) -> bool {
        rt::object!(VectorUsizePairUsize, matches = find_max_bipartite_matching(matrix));
        let max_flow = VectorUsizePairUsize::size(matches);
        if (Self::match_flags(this) & UnorderedMatcherRequire::SUPERSET) as i32 != 0
            && max_flow < MatchMatrix::rhs_size(matrix)
        {
            if MatchResultListener::is_interested(listener) {
                MatchResultListener::shl_i8::<30>(MatchResultListener::shl::<usize>(MatchResultListener::shl_i8::<5>(MatchResultListener::shl::<usize>(MatchResultListener::shl_i8::<89>(listener, rt::literal(b"where no permutation of the elements can satisfy all matchers, and the closest match is \0")), &raw const max_flow), rt::literal(b" of \0")), &MatchMatrix::rhs_size(matrix)), rt::literal(b" matchers with the pairings:\n\0"));
                log_element_matcher_pair_vec(matches, MatchResultListener::stream(listener));
            }
            return false;
        }
        if (Self::match_flags(this) & UnorderedMatcherRequire::SUBSET) as i32 != 0
            && max_flow < MatchMatrix::lhs_size(matrix)
        {
            if MatchResultListener::is_interested(listener) {
                MatchResultListener::shl_i8::<30>(
                    MatchResultListener::shl::<usize>(
                        MatchResultListener::shl_i8::<5>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<65>(
                                    listener,
                                    rt::literal(b"where not all elements can be matched, and the closest match is \0"),
                                ),
                                &raw const max_flow,
                            ),
                            rt::literal(b" of \0"),
                        ),
                        &MatchMatrix::rhs_size(matrix),
                    ),
                    rt::literal(b" matchers with the pairings:\n\0"),
                );
                log_element_matcher_pair_vec(matches, MatchResultListener::stream(listener));
            }
            return false;
        }
        if VectorUsizePairUsize::size(matches) > 1 {
            if MatchResultListener::is_interested(listener) {
                let mut sep: *const i8 = c"where:\n".as_ptr();
                let mut mi: usize = 0;
                while mi < VectorUsizePairUsize::size(matches) {
                    MatchResultListener::shl::<usize>(
                        MatchResultListener::shl_i8::<25>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<13>(
                                    MatchResultListener::shl_3::<*const i8, CharTraitsI8>(listener, &raw const sep),
                                    rt::literal(b" - element #\0"),
                                ),
                                &raw const (*VectorUsizePairUsize::index_mut(matches, mi)).first,
                            ),
                            rt::literal(b" is matched by matcher #\0"),
                        ),
                        &raw const (*VectorUsizePairUsize::index_mut(matches, mi)).second,
                    );
                    sep = c",\n".as_ptr();
                    mi += 1;
                }
            }
        }
        true
    }
}
