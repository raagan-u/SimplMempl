## SimpleMempl

# A project where for every problem I face, I look up certain DS and Algos, learn and implement them.

NOTE: I am not much of a pure DSA grinding guy, so more of a need/outcome based learning that actually makes sense and helps me

1. As of now, *node* owns mempool, blockchain and a validator pipeline.
2. In init version , we submit txes to a single node.
3. The validator pipline executes a vector of functions, that adheres to the required template.
 1. Why did I go with closures rather than traits ? Keeping it simple for now, the current requirement is having dynamic checks. 
 2. To Avoid creation of structs and maintaining its states, I have Vec of closures.

# Data Structures used

1. Mempool now instead of plain Vec, has `PriorityQueue<Transaction>`. The Queue is of Max Heap by default now to support extracting higher fee txes and include in block. The comparison is now default PartialOrd. A custom override of the comparison trait is to be done, to hold our logic of calculating fee and weight based priority value.
