use aoc::year2016::day22::*;

// No example data, using synthetic generated test case.
// The empty node is below a wall of large nodes that extends to the right edge.
const GENERATED: &str = "\
root@ebhq-gridcenter# df -h
Filesystem              Size  Used  Avail  Use%
/dev/grid/node-x0-y0     92T   72T    20T   78%
/dev/grid/node-x0-y1     89T   65T    24T   73%
/dev/grid/node-x0-y2     89T   66T    23T   74%
/dev/grid/node-x0-y3     86T   71T    15T   82%
/dev/grid/node-x0-y4     92T   65T    27T   70%
/dev/grid/node-x1-y0     89T   66T    23T   74%
/dev/grid/node-x1-y1     87T   69T    18T   79%
/dev/grid/node-x1-y2     88T   69T    19T   78%
/dev/grid/node-x1-y3     88T   67T    21T   76%
/dev/grid/node-x1-y4     87T   71T    16T   81%
/dev/grid/node-x2-y0     92T   69T    23T   75%
/dev/grid/node-x2-y1     86T   72T    14T   83%
/dev/grid/node-x2-y2    504T  494T    10T   98%
/dev/grid/node-x2-y3     94T   64T    30T   68%
/dev/grid/node-x2-y4     89T   73T    16T   82%
/dev/grid/node-x3-y0     88T   70T    18T   79%
/dev/grid/node-x3-y1     90T   64T    26T   71%
/dev/grid/node-x3-y2    507T  492T    15T   97%
/dev/grid/node-x3-y3     89T   71T    18T   79%
/dev/grid/node-x3-y4     86T   66T    20T   76%
/dev/grid/node-x4-y0     93T   73T    20T   78%
/dev/grid/node-x4-y1     85T   70T    15T   82%
/dev/grid/node-x4-y2    510T  496T    14T   97%
/dev/grid/node-x4-y3     90T   67T    23T   74%
/dev/grid/node-x4-y4     90T   64T    26T   71%
/dev/grid/node-x5-y0     91T   72T    19T   79%
/dev/grid/node-x5-y1     85T   68T    17T   80%
/dev/grid/node-x5-y2    508T  501T     7T   98%
/dev/grid/node-x5-y3     90T   66T    24T   73%
/dev/grid/node-x5-y4     89T    0T    89T    0%
/dev/grid/node-x6-y0     85T   73T    12T   85%
/dev/grid/node-x6-y1     94T   64T    30T   68%
/dev/grid/node-x6-y2    510T  505T     5T   99%
/dev/grid/node-x6-y3     93T   66T    27T   70%
/dev/grid/node-x6-y4     89T   67T    22T   75%
/dev/grid/node-x7-y0     93T   71T    22T   76%
/dev/grid/node-x7-y1     93T   73T    20T   78%
/dev/grid/node-x7-y2    501T  491T    10T   98%
/dev/grid/node-x7-y3     85T   73T    12T   85%
/dev/grid/node-x7-y4     88T   68T    20T   77%";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 33);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 44);
}
