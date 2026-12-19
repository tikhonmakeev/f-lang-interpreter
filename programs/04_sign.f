// sign of a num
// prog runs its elements one by one
(func sign (x)    // defines my func  `sign`
  (prog ()
    (cond (less x 0) (return -1))
    (cond (greater x 0) (return 1))
    (return 0)))
(sign -8)  // -1
(sign 0)  // 0
(sign 5)  // 1
