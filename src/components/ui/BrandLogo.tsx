import React from "react";

interface BrandLogoProps {
  size?: number;
  className?: string;
}

export const BrandLogo: React.FC<BrandLogoProps> = ({ size = 36, className = "" }) => {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 40 40"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={`shrink-0 ${className}`}
      aria-label="FranzReport Logo"
    >
      <rect width="40" height="40" rx="10" fill="#2563EB" />
      <rect x="3" y="3" width="34" height="34" rx="8" stroke="#60A5FA" strokeOpacity="0.35" strokeWidth="1" />
      <path d="M10 28V12H21V15.2H13.6V18.6H19.6V21.8H13.6V28H10Z" fill="white" />
      <path d="M23.5 28V19H26.5V28H23.5Z" fill="#93C5FD" />
      <path d="M28.5 28V14H31.5V28H28.5Z" fill="white" />
    </svg>
  );
};
