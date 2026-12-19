import { useEffect, useState, useCallback } from 'react'
import { getWorking, subscribe, loadFromGitHub, saveToGitHub, isDirty, getMeta, updateWorking, discard } from './contentStore'
import type { PortfolioContent } from '@/types'

export function useContent() {
  const [, tick] = useState(0)
  useEffect(() => subscribe(() => tick((n) => n + 1)), [])
  const content = getWorking()
  return {
    content,
    dirty: isDirty(),
    meta: getMeta(),
    reload: loadFromGitHub,
    save: saveToGitHub,
    update: updateWorking,
    discard,
  }
}
