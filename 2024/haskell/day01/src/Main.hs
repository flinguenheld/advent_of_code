{-# LANGUAGE OverloadedStrings #-}

module Main (main) where
import qualified Data.Text.IO as TIO
import qualified Data.Text as T
import qualified Data.Text.Read as TR
import Data.Either (fromRight)
import Data.List (sort)

main :: IO ()
main = do
  -- file <- TIO.readFile "input_example.txt"
  file <- TIO.readFile "input.txt"

  let content = filter (/= "") $ T.split (\c -> c `elem` [' ', '\n']) file

  let left = sort $ foldl' (\acc (v, i) -> if even i then toInt v : acc else acc) [] (zip content [0..])
  let right = sort $ foldl' (\acc (v, i) -> if odd i then toInt v : acc else acc) [] (zip content [0..])

  -- Part one
  let p1 = foldl' (\acc (l, r) -> acc + abs (r - l)) 0 (zip left right)

  -- Part two
  let p2 = foldl' (\acc l -> acc + l * (length $ filter (==l) right)) 0 left

  -- 
  putStrLn ("Part one: " ++ show p1)
  putStrLn ("Part one: " ++ show p2)
  where
    toInt :: T.Text -> Int
    toInt t = case TR.signed TR.decimal t of
      Left _ -> 0
      Right (n, _) -> n
