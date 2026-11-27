import * as React from "react"
import { Check, ChevronsUpDown } from "lucide-react"
import { useVirtualizer } from "@tanstack/react-virtual"
import * as PopoverPrimitive from "@radix-ui/react-popover"

import { cn } from "@/lib/utils"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"

const Popover = PopoverPrimitive.Root
const PopoverTrigger = PopoverPrimitive.Trigger
const PopoverContent = PopoverPrimitive.Content

interface ComboboxProps {
  options: string[]
  value: string
  onChange: (value: string) => void
  placeholder?: string
  searchPlaceholder?: string
  emptyText?: string
  disabled?: boolean
}

export function Combobox({
  options,
  value,
  onChange,
  placeholder = "选择...",
  searchPlaceholder = "搜索...",
  emptyText = "未找到匹配项",
  disabled = false,
}: ComboboxProps) {
  const [open, setOpen] = React.useState(false)
  const [search, setSearch] = React.useState("")
  const [activeIndex, setActiveIndex] = React.useState(0)
  const [scrollElement, setScrollElement] = React.useState<HTMLDivElement | null>(null)

  // 使用 callback ref 来跟踪滚动容器
  const listRef = React.useCallback((node: HTMLDivElement | null) => {
    setScrollElement(node)
  }, [])

  // 过滤选项
  const filteredOptions = React.useMemo(() => {
    if (!search) return options
    const lowerSearch = search.toLowerCase()
    return options.filter((option) =>
      option.toLowerCase().includes(lowerSearch)
    )
  }, [options, search])

  // 虚拟滚动配置
  const virtualizer = useVirtualizer({
    count: filteredOptions.length,
    getScrollElement: () => scrollElement,
    estimateSize: () => 32,
    overscan: 5,
    enabled: scrollElement !== null,
  })

  // 重置活动索引
  React.useEffect(() => {
    setActiveIndex(0)
  }, [search])

  // 滚动到活动项
  React.useEffect(() => {
    if (activeIndex >= 0 && scrollElement) {
      virtualizer.scrollToIndex(activeIndex, { align: "auto" })
    }
  }, [activeIndex, virtualizer, scrollElement])

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (!open) {
      if (e.key === "Enter" || e.key === " ") {
        setOpen(true)
        e.preventDefault()
      }
      return
    }

    switch (e.key) {
      case "ArrowDown":
        e.preventDefault()
        setActiveIndex((prev) => 
          prev < filteredOptions.length - 1 ? prev + 1 : prev
        )
        break
      case "ArrowUp":
        e.preventDefault()
        setActiveIndex((prev) => (prev > 0 ? prev - 1 : prev))
        break
      case "Enter":
        e.preventDefault()
        if (filteredOptions[activeIndex]) {
          onChange(filteredOptions[activeIndex])
          setOpen(false)
          setSearch("")
        }
        break
      case "Escape":
        e.preventDefault()
        setOpen(false)
        setSearch("")
        break
    }
  }

  const selectedLabel = React.useMemo(() => {
    return options.find((opt) => opt === value) || value
  }, [options, value])

  const handleOpenChange = React.useCallback((nextOpen: boolean) => {
    setOpen(nextOpen)
  }, [])

  // 当 Popover 打开时，重置搜索和滚动状态
  React.useEffect(() => {
    if (open) {
      setSearch("")
      setActiveIndex(0)
    } else {
      // Popover 关闭时，重置滚动容器引用（因为 DOM 已被卸载）
      setScrollElement(null)
    }
  }, [open])

  return (
    <Popover open={open} onOpenChange={handleOpenChange}>
      <PopoverTrigger asChild>
        <Button
          variant="outline"
          role="combobox"
          aria-expanded={open}
          className="w-full justify-between"
          disabled={disabled}
          onKeyDown={handleKeyDown}
        >
          <span className="truncate">{value ? selectedLabel : placeholder}</span>
          <ChevronsUpDown className="ml-2 h-4 w-4 shrink-0 opacity-50" />
        </Button>
      </PopoverTrigger>
      <PopoverContent 
        className="w-[--radix-popover-trigger-width] p-0" 
        align="start"
      >
        <div className="bg-popover text-popover-foreground border rounded-md shadow-md">
          <Input
            placeholder={searchPlaceholder}
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            onKeyDown={handleKeyDown}
            className="border-0 border-b rounded-b-none focus-visible:ring-0 focus-visible:ring-offset-0"
            autoFocus
          />
          <div
            ref={listRef}
            className="max-h-[300px] overflow-y-auto overflow-x-hidden"
          >
            {filteredOptions.length === 0 ? (
              <div className="py-6 text-center text-sm text-muted-foreground">
                {emptyText}
              </div>
            ) : scrollElement === null ? (
              // 当滚动容器未就绪时，直接渲染所有项（避免闪烁）
              <div>
                {filteredOptions.map((option, index) => {
                  const isSelected = option === value
                  return (
                    <div
                      key={option}
                      onClick={() => {
                        onChange(option)
                        setOpen(false)
                        setSearch("")
                      }}
                      onMouseEnter={() => setActiveIndex(index)}
                      className={cn(
                        "w-full cursor-pointer px-2 py-1.5 text-sm flex items-center",
                        index === activeIndex && "bg-accent text-accent-foreground",
                        isSelected && index !== activeIndex && "bg-accent/50"
                      )}
                    >
                      <Check
                        className={cn(
                          "mr-2 h-4 w-4",
                          isSelected ? "opacity-100" : "opacity-0"
                        )}
                      />
                      {option}
                    </div>
                  )
                })}
              </div>
            ) : (
              <div
                style={{
                  height: `${virtualizer.getTotalSize()}px`,
                  width: "100%",
                  position: "relative",
                }}
              >
                {virtualizer.getVirtualItems().map((virtualItem) => {
                  const option = filteredOptions[virtualItem.index]
                  const isActive = virtualItem.index === activeIndex
                  const isSelected = option === value

                  return (
                    <div
                      key={option}
                      onClick={() => {
                        onChange(option)
                        setOpen(false)
                        setSearch("")
                      }}
                      onMouseEnter={() => setActiveIndex(virtualItem.index)}
                      className={cn(
                        "absolute top-0 left-0 w-full cursor-pointer px-2 py-1.5 text-sm flex items-center",
                        isActive && "bg-accent text-accent-foreground",
                        isSelected && !isActive && "bg-accent/50"
                      )}
                      style={{
                        height: `${virtualItem.size}px`,
                        transform: `translateY(${virtualItem.start}px)`,
                      }}
                    >
                      <Check
                        className={cn(
                          "mr-2 h-4 w-4",
                          isSelected ? "opacity-100" : "opacity-0"
                        )}
                      />
                      {option}
                    </div>
                  )
                })}
              </div>
            )}
          </div>
        </div>
      </PopoverContent>
    </Popover>
  )
}