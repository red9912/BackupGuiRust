import React, { useState } from 'react';
import { Dropdown, DropdownButton } from 'react-bootstrap';
import FlagComponent from './FlagComponent';


function LanguageComponent({language, updateLanguage}) {

  const handleSelect = (lang) => {
    updateLanguage(lang);
  };

  return (
    <DropdownButton id="dropdown-basic-button" title={language} onSelect={handleSelect}>
      <Dropdown.Item eventKey="EN"><i className="gb flag"></i> EN</Dropdown.Item>
      <Dropdown.Item eventKey="IT"><i className="it flag"></i> IT</Dropdown.Item>
    </DropdownButton>
  );
}

export default LanguageComponent;
