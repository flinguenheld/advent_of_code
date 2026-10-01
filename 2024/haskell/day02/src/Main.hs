{-# LANGUAGE OverloadedStrings #-}

module Main (main) where

import qualified Data.Text.IO as TIO
import qualified Data.Text as T
import qualified Data.Text.Read as TR
import Data.Either (fromRight)
import Data.List (sort)

main :: IO ()
main = do
  file <- TIO.readFile "input.txt"
  -- file <- TIO.readFile "input_example.txt"

  let lines = filter (/="") $ T.splitOn "\n" file
  let values = map (\l -> map toInt (T.splitOn " " l)) lines

  -- Part one
  let p1 = length $ filter (\l -> (isFollowing l) || (isFollowing $ reverse l)) values

  -- Part two
  let p2 = length $ filter (\l -> (isTolerated l) || (isTolerated $ reverse l)) values

  putStrLn ("Part one: " ++ show p1)
  putStrLn ("Part two: " ++ show p2)

  where
    isFollowing :: [Int] -> Bool
    isFollowing (x:y:xs)
      | null xs   = isOk
      | isOk      = isFollowing (y:xs)
      | otherwise = False
      where
        isOk = y > x && y < x + 4

    isTolerated :: [Int] -> Bool
    isTolerated xs = go 0
      where
        go idx
          | idx >= length xs = False
          | otherwise = case isFollowing $ (take idx xs ++ drop (idx + 1) xs) of
                      True -> True
                      False -> go (idx+1)

    toInt :: T.Text -> Int
    toInt t = case TR.signed TR.decimal t of
      Left _ -> 0
      Right (n, _) -> n
