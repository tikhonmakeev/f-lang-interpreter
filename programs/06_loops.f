// loops: exmpl the first power of two that is bigger than a limit
(func powerAbove (limit)  // func powerAbove: <function>
  (prog (p)  // p is a local variable
    (setq p 1)
    (while (lesseq p limit) (setq p (times p 2)))  // while p <= limit
    (return p)))
(powerAbove 100)  // 128
(powerAbove 1000)  // 1024

// break stops a loop early: counter while n is not 5
(setq n 0)  // 0
(while true (cond (equal n 5) (break) (setq n (plus n 1))))  // a loop gives null
n  // 5
